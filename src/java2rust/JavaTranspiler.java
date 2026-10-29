package java2rust;

import com.github.javaparser.ParserConfiguration;
import com.github.javaparser.StaticJavaParser;
import com.github.javaparser.ast.Node;
import com.github.javaparser.ast.body.MethodDeclaration;
import com.github.javaparser.ast.expr.Expression;
import com.github.javaparser.ast.expr.Name;
import com.github.javaparser.ast.stmt.Statement;
import com.github.javaparser.ast.type.Type;
import com.github.javaparser.quality.NotNull;
import com.github.javaparser.resolution.declarations.ResolvedInterfaceDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedMethodDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedReferenceTypeDeclaration;
import com.github.javaparser.resolution.types.ResolvedReferenceType;
import com.github.javaparser.resolution.types.ResolvedType;
import com.github.javaparser.resolution.types.ResolvedWildcard;
import com.github.javaparser.symbolsolver.JavaSymbolSolver;
import com.github.javaparser.symbolsolver.resolution.typesolvers.CombinedTypeSolver;
import com.github.javaparser.symbolsolver.resolution.typesolvers.JarTypeSolver;
import com.github.javaparser.symbolsolver.resolution.typesolvers.ReflectionTypeSolver;
import com.github.javaparser.utils.SourceZip;
import javaparser.SourceZipTypeSolver;
import org.apache.commons.io.FilenameUtils;
import org.jspecify.annotations.NonNull;
import org.jspecify.annotations.Nullable;

import java.io.File;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.*;
import java.util.function.Supplier;
import java.util.function.UnaryOperator;

public final class JavaTranspiler {
	/// Built-in mapping from common JDK types to their Rust equivalents.
	/// Consulted in describeViaId before the /* Java */ fallback so that
	/// params and locals agree on how JDK types are rendered.
	private static final Map<String, String> JDK_TYPES = Map.ofEntries(
		Map.entry("java.lang.String", "String"),
		Map.entry("java.lang.Integer", "i32"),
		Map.entry("java.lang.Long", "i64"),
		Map.entry("java.lang.Double", "f64"),
		Map.entry("java.lang.Float", "f32"),
		Map.entry("java.lang.Boolean", "bool"),
		Map.entry("java.lang.Byte", "i8"),
		Map.entry("java.lang.Short", "i16"),
		Map.entry("java.lang.Character", "u16"),
		Map.entry("java.lang.Object", "()"),
		Map.entry("java.util.List", "Vec"),
		Map.entry("java.util.Map", "HashMap"),
		Map.entry("java.util.Set", "HashSet")
	);

	public final List<RustJar> crates = new ArrayList<>();
	public final JavaSymbolSolver solver;
	public final TranspilerTypeSolver externalTypeSolver;
	private final CombinedTypeSolver solvers = new CombinedTypeSolver();
	private final Set<File> directories = new HashSet<>();
	private final HashMap<String, String> names = new HashMap<>();
	private final Map<String, RustItem> items = new HashMap<>();
	private final Set<String> errors = new HashSet<>();
	private final Map<String, FunctionInfo> methods = new HashMap<>();
	/// D-T12-2: anonymous class creation nodes that flatten to a top-level
	/// `struct`, mapped to that struct's name (populated by DeclVisitor).
	public final Map<Node, String> anonClasses = new IdentityHashMap<>();

	public JavaTranspiler() {
		this.solver = new JavaSymbolSolver(solvers);
		solvers.setExceptionHandler(CombinedTypeSolver.ExceptionHandlers.IGNORE_ALL);
		solvers.add(new ReflectionTypeSolver());
		externalTypeSolver = new TranspilerTypeSolver(this);
		solvers.add(externalTypeSolver);
	}

	public @Nullable RustPackage locate(Name name) {
		while (true) {
			for (RustJar crate : crates) {
				String path = name.asString();
				RustPackage pkg = crate.lib.locate(path);
				if (pkg != null)
					return pkg;
			}
			Optional<Name> qualifier = name.getQualifier();
			if (qualifier.isEmpty())
				return null;
			name = qualifier.get();
		}
	}

	public void addMavenDependency(String maven) throws Exception {
		String[] components = maven.split(":", 4);
		if (components.length != 3)
			throw new Exception("Invalid maven dependency string '" + maven + "'");
		String[] path = components[0].split("\\.");
		Path resolved = Paths
			.get(System.getProperty("user.home"), ".m2")
			.resolve("repository", path)
			.resolve(components[1], components[2]);
		Path sources = resolved
			.resolve(components[1] + "-" + components[2] + "-sources.jar")
			.toRealPath();

		if (Files.exists(sources)) {
			addSourceZip(maven, components[1], sources);
			return;
		}
		System.out.println("\tCould not locate sources jar");

		Path jar = resolved.resolve(components[1] + "-" + components[2] + ".jar").toRealPath();
		if (!Files.exists(jar))
			throw new Exception("Could not locate '%s' at '%s'".formatted(maven, jar));
		System.out.println("\tRegistered jar");
		solvers.add(new JarTypeSolver(jar));
	}

	public void addSourceZip(String id, String name, Path path) throws IOException {
		SourceZip zip = new SourceZip(path, StaticJavaParser.getParserConfiguration());
		SourceZipTypeSolver solver = new SourceZipTypeSolver(zip);
		solvers.add(solver);

		System.out.println("\tParsing sources jar...");
		solver.parseIfNecessary();
		for (Path file : solver.paths)
			System.out.printf("\t%s\n", file);
		System.out.printf("\tParsed %s source files%n", solver.paths.size());
		System.out.printf("\tRegistered %s types%n", solver.types.size());

		RustJar jar = RustJar.sources(id, name, zip);
		addJar(jar);
	}

	public void addJar(RustJar jar) {
		//TODO: ensure preliminary visits are made?
		crates.add(jar);
	}

	public void addSourceDirectory(File input) {
		File src = input.toPath().resolve("src").toFile();
		RustJar jar = new RustJar(
			input.getAbsolutePath(),
			FilenameUtils.removeExtension(input.getName()),
			src.toPath());
		addJar(jar);
		if (directories.contains(src))
			return;
		if (!addItem(src, src, jar, jar.lib))
			return;
		System.out.printf("\tParsed %s source files%n", jar.units.size());
	}

	public void addSourceCode(String filename, String code) {
		if (crates.isEmpty()) {
			crates.add(new RustJar("test", "test", Path.of("test")));
		}
		RustJar jar = crates.getFirst();
		jar.addSourceCode(Path.of(filename), jar.lib, code);
	}

	public void addScript(String filename, String code) {
		if (crates.isEmpty())
			crates.add(new RustJar("test", "test", Path.of("test")));
		RustJar jar = crates.getFirst();
		jar.addSourceCode(Path.of(filename), jar.lib, code);
	}

	public void register(FunctionInfo method) {
		methods.put(method.id, method);
	}

	public @Nullable FunctionInfo method(@NotNull String qualifiedSignature) {
		FunctionInfo m = methods.get(qualifiedSignature);
		if (m == null && errors.add(qualifiedSignature))
			System.err.printf("Unknown method (not registered) '%s'\n".formatted(qualifiedSignature));
		return m;
	}

	public @Nullable FunctionInfo method(@NotNull ResolvedMethodDeclaration resolved) {
		return methods.get(resolved.getQualifiedSignature());
	}

	/// The info for a method declaration, created (and stored on the node)
	/// when the declaration was not visited by the preanalyze pass.
	public @NonNull FunctionInfo method(@NotNull MethodDeclaration decl) {
		MethodInfo method = RustData.method(decl);
		if (method == null) {
			method = new MethodInfo(null, decl, decl.resolve());
			RustData.method(decl, method);
			methods.put(method.id, method);
		}
		return method;
	}

	public long numberOfTasksToAnalyze() {
		return this.crates.size();
	}

	public void preanalyze() {
		externalTypeSolver.reload();
		//TODO: Also build id-to-module cache? for import resolution
		for (RustJar jar : crates)
			jar.preanalyze(this);
	}

	public void analyze() {
		for (RustJar jar : crates)
			jar.analyze(this);
		//TODO: infer dependencies between crates?
	}

	public void generate(Path output) throws IOException {
		for (RustJar jar : crates)
			jar.generate(output);
	}

	/// Runs the full pipeline (preanalyze + analyze) on a single Java source
	/// string and returns the generated Rust. Shared by the JUnit test harness
	/// and the `tests` CLI subcommand so there is one implementation of the
	/// "transpile one snippet" path.
	public static String transpile(String java, ParserConfiguration.LanguageLevel languageLevel) {
		JavaTranspiler transpiler = new JavaTranspiler();
		ParserConfiguration config = new ParserConfiguration();
		config.setLanguageLevel(languageLevel);
		config.setSymbolResolver(transpiler.solver);
		StaticJavaParser.setConfiguration(config);
		transpiler.addSourceCode("test.java", java);
		transpiler.preanalyze();
		transpiler.analyze();
		StringBuilder sb = new StringBuilder();
		RustJar crate = transpiler.crates.getFirst();
		for (RustUnit unit : crate.units) {
			if (crate.units.size() > 1) {
				sb.append("// ");
				sb.append(unit.path);
			}
			sb.append("\n");
			sb.append(unit);
			sb.append("\n");
		}
		return sb.toString().trim();
	}

	public void register(RustItem item) {
		names.put(item.id(), item.path());
		items.put(item.id(), item);
	}

	/// The registered IR item for a resolved type id, if any.
	public @Nullable RustItem item(String id) {
		return items.get(id);
	}

	public void registerName(String id, String name) {
		names.put(id, name);
	}

	public String nameOf(String id) {
		return names.get(id);
	}

	public String describe(Type type) {
		if (type.isVoidType())
			return "()";
		try {
			ResolvedType ty = type.resolve();
			if (ty != null)
				return describe(ty);
		} catch (Throwable e) {
			System.err.printf("Couldn't describe type: %s\n", e.getLocalizedMessage());
			return "/* %s */ %s".formatted(e.getMessage(), type);
		}
		return "/* Java */ %s".formatted(type);
	}

	public String describe(@NotNull ResolvedType ty) {
		if (ty.isPrimitive())
			return switch (ty.asPrimitive()) {
				case BYTE -> "i8";
				case SHORT -> "i16";
				case CHAR -> "u16";
				case INT -> "i32";
				case LONG -> "i64";
				case BOOLEAN -> "bool";
				case FLOAT -> "f32";
				case DOUBLE -> "f64";
			};
		if (ty.isArray())
			return "&[%s]".formatted(describe(ty.asArrayType().getComponentType()));
		if (ty.isReferenceType()) {
			ResolvedReferenceType ref = ty.asReferenceType();
			String id = ref.getId();
			if (names.get(id) instanceof String name)
				return name;
			// D1: JDK aliases are printed bare WITH their type arguments
			// (java.util.List<String> → Vec<String>).
			if (JDK_TYPES.get(id) instanceof String mapped)
				return withTypeArgs(mapped, ref);
			return this.describeViaId(id, ref.describe());
		}
		if (ty.isTypeVariable())
			return ty.asTypeVariable().describe();
		throw new UnsupportedOperationException("Unknown ResolvedType " + ty);
	}

	/// D1: the Rust name for a resolvable reference type — its JDK alias
	/// (`java.util.List` → `Vec`, `java.lang.Integer` → `i32`, …) or its
	/// bare simple name (`java.util.Optional` → `Optional`). Type arguments
	/// are added by the caller.
	public String typeName(@NotNull ResolvedReferenceType ref) {
		if (JDK_TYPES.get(ref.getId()) instanceof String mapped)
			return mapped;
		String qualified = ref.getQualifiedName();
		return qualified.substring(qualified.lastIndexOf('.') + 1);
	}

	/// D-T12-2: true when the target type of an anonymous class is an
	/// interface with exactly one abstract (non-static) method — the
	/// expression prints as a Rust closure.
	public static boolean isSam(@Nullable Type type) {
		if (type == null)
			return false;
		try {
			ResolvedType ty = type.resolve();
			if (ty.isReferenceType()) {
				ResolvedReferenceTypeDeclaration decl = ty
					.asReferenceType()
					.getTypeDeclaration()
					.orElse(null);
				if (decl instanceof ResolvedInterfaceDeclaration iface) {
					// Abstract = declared, not static, not default.
					long abstracts = iface
						.getDeclaredMethods()
						.stream()
						.filter(m -> !m.isStatic() && !m.isDefaultMethod())
						.count();
					return abstracts == 1;
				}
			}
		} catch (Throwable t) {
			System.err.printf("In isSam: %s\n", t.getLocalizedMessage());
		}
		return false;
	}

	private String withTypeArgs(String name, ResolvedReferenceType ref) {
		List<ResolvedType> args = ref.typeParametersValues();
		if (args.isEmpty())
			return name;
		StringBuilder sb = new StringBuilder(name).append('<');
		for (int i = 0; i < args.size(); i++) {
			if (i > 0)
				sb.append(", ");
			sb.append(describeTypeArg(args.get(i)));
		}
		return sb.append('>').toString();
	}

	private String describeTypeArg(ResolvedType arg) {
		if (arg.isWildcard()) {
			// D1: wildcards drop to their bound (`? extends T`, `? super T` → `T`)
			ResolvedWildcard w = arg.asWildcard();
			if (w.isBounded())
				return describe(w.getBoundedType());
			return "?";
		}
		try {
			return describe(arg);
		} catch (Throwable t) {
			return "/* Java */";
		}
	}

	public String describe(@NotNull ResolvedReferenceTypeDeclaration ty) {
		return describeViaId(ty.getId(), ty.getName());
	}

	private String describeViaId(@NotNull String id, String insert) {
		return describeViaId(id, () -> insert);
	}

	private String describeViaId(@NotNull String id, Supplier<String> insert) {
		if (names.get(id) instanceof String name)
			return name;
		if (JDK_TYPES.get(id) instanceof String mapped)
			return mapped;
		if (errors.add(id))
			System.err.printf("Unknown identifier (not related to type solving) '%s'%n", id);
		//		String name = insert.get().replace(".", "::");
		//		return names.put(id, name);
		return "/* Java */ %s /**/".formatted(id.replace(".", "::"));
	}

	private String describeViaId(@NotNull String id, String insert, UnaryOperator<String> convert) {
		return describeViaId(id, () -> convert.apply(insert));
	}

	public String nameOf(String id, String defaultValue) {
		String name = names.get(id);
		return name == null ? defaultValue : name;
	}

	/// Returns true if a reference type should be printed with a leading `&`
	/// in a method parameter. JDK-mapped types (String, i32, Vec, …) are
	/// passed by value, so they do not need a reference; custom class
	/// reference types do.
	public boolean needsRef(@NotNull ResolvedType ty) {
		if (!ty.isReferenceType())
			return false;
		String id = ty.asReferenceType().getId();
		return !JDK_TYPES.containsKey(id);
	}

	public String describe(Expression expr) {
		if (expr == null)
			return "";
		RustVisitor visitor = new RustVisitor(this);
		expr.accept(visitor, null);
		return visitor.toString();
	}

	public String describe(Statement stmt, @Nullable FunctionInfo method) {
		if (stmt == null)
			return "";
		RustVisitor visitor = new RustVisitor(this);
		visitor.method = method;
		if (method != null)
			visitor.item = method.item();
		stmt.accept(visitor, null);
		return visitor.toString();
	}

	private boolean addSubItem(File input, File root, RustJar jar, RustPackage parentModule) {
		String moduleName = FilenameUtils.removeExtension(input.getName());
		RustPackage module = parentModule.submodule(moduleName, RustVisibility.PUB);
		boolean added = addItem(input, root, jar, module);
		if (!added)
			module.delete();
		return added;
	}

	private boolean addItem(File input, File root, RustJar jar, RustPackage module) {
		File[] children = input.listFiles();
		if (children == null) {
			if (input.getPath().endsWith(".java")) {
				try {
					jar.add(input.toPath(), module);
				} catch (IOException e) {
					System.err.printf("Couldn't add unit to jar: %s\n", e);
				}
				return true;
			}
			return false;
		}

		boolean containsSource = false;
		for (File file : children)
			if (addSubItem(file, root, jar, module))
				containsSource = true;
		if (containsSource)
			directories.add(input);
		return true;
	}
}
