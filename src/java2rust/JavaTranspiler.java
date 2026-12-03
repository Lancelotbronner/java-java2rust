package java2rust;

import com.github.javaparser.ParserConfiguration;
import com.github.javaparser.ast.body.ClassOrInterfaceDeclaration;
import com.github.javaparser.ast.expr.Expression;
import com.github.javaparser.ast.stmt.Statement;
import com.github.javaparser.resolution.declarations.ResolvedClassDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedMethodDeclaration;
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

public final class JavaTranspiler {
	/// All diagnostic output (stderr) goes through this collector.
	public final Diagnostics diagnostics = new Diagnostics();
	/// Parser configuration owned by this transpilation run.
	public final ParserConfiguration parserConfiguration = new ParserConfiguration();
	/// Type id → Rust name / IR item; qualified signature → {@link FunctionInfo}.
	public final NameRegistry registry = new NameRegistry(diagnostics);
	/// Java type → printed Rust name.
	public final TypeMapper typeMapper = new TypeMapper(registry, diagnostics);

	public final List<RustJar> crates = new ArrayList<>();
	public final JavaSymbolSolver solver;
	public final TranspilerTypeSolver externalTypeSolver;
	private final CombinedTypeSolver solvers = new CombinedTypeSolver();
	private final Set<File> directories = new HashSet<>();

	public JavaTranspiler() {
		this(ParserConfiguration.LanguageLevel.JAVA_25);
	}

	public JavaTranspiler(ParserConfiguration.LanguageLevel languageLevel) {
		parserConfiguration.setLanguageLevel(languageLevel);
		this.solver = new JavaSymbolSolver(solvers);
		solvers.setExceptionHandler(CombinedTypeSolver.ExceptionHandlers.IGNORE_ALL);
		solvers.add(new ReflectionTypeSolver());
		externalTypeSolver = new TranspilerTypeSolver(this);
		solvers.add(externalTypeSolver);
		parserConfiguration.setSymbolResolver(solver);
	}

	/// Runs the full pipeline (preanalyze + analyze) on a single Java source
	/// string and returns the generated Rust. Shared by the JUnit test harness
	/// and the `tests` CLI subcommand so there is one implementation of the
	/// "transpile one snippet" path.
	public static String transpile(String java, ParserConfiguration.LanguageLevel languageLevel) {
		JavaTranspiler transpiler = new JavaTranspiler(languageLevel);
		transpiler.addSourceCode("test.java", java);
		PreanalysisResult preanalysis = transpiler.preanalyze();
		transpiler.analyze(preanalysis);
		StringBuilder sb = new StringBuilder();
		RustJar crate = transpiler.crates.getFirst();
		transpiler.registry.printing = crate.name;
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

	public void addSourceCode(String filename, String code) {
		if (crates.isEmpty()) {
			crates.add(new RustJar("test", "test", Path.of("test"), diagnostics, parserConfiguration));
		}
		RustJar jar = crates.getFirst();
		jar.addSourceCode(Path.of(filename), jar.lib, code);
	}

	public PreanalysisResult preanalyze() {
		externalTypeSolver.reload();
		//TODO: Also build id-to-module cache? for import resolution
		for (RustJar jar : crates)
			jar.preanalyze(this);
		return PreanalysisResult.snapshot(crates, registry.allItems());
	}

	public AnalysisResult analyze(PreanalysisResult preanalysis) {
		composeSupers();
		// D-MUT: `&mut self` must be settled before any signature is rendered.
		propagateSelfMut();
		// Signatures are printed inside other items’ type-level blocks (an `impl <super> for <sub>`
		// block re-prints the superclass’s methods, wherever that class was declared), so every
		// item analyzes its members before any item analyzes its types: otherwise a superclass
		// declared after its subclass renders `null` parameters and return types.
		for (RustJar jar : crates) {
			// D-PATH: type paths cached while analyzing belong to the crate analyzed.
			registry.printing = jar.name;
			jar.analyzeMembers(this);
		}
		for (RustJar jar : crates) {
			// D-PATH: type paths cached while analyzing belong to the crate analyzed.
			registry.printing = jar.name;
			jar.analyzeTypes(this);
			//TODO: infer dependencies between crates?
		}
		return new AnalysisResult(preanalysis, List.copyOf(registry.allMethods()));
	}

	public AnalysisResult analyze() {
		return analyze(PreanalysisResult.snapshot(crates, registry.allItems()));
	}

	/// D7: give every subclass its composed half (`struct A { base: B, … }`,
	/// {@link BaseFieldInfo}), which is what both an inherited field read
	/// ({@link RustVisitor.baseDepth}) and `super.<member>`
	/// ({@link RustVisitor.visit(SuperExpr, Object)}) print through. It runs after every
	/// crate is preanalyzed rather than inside {@link JavaPreanalyzer}: while a subclass is visited,
	/// a superclass declared later in the crate has no {@link RustItem} — let alone fields —
	/// so the half was skipped there and the bodies read a field their struct never declared.
	/// A registered class superclass always contributes a half, even one with no fields: an
	/// inherited method is still called through it (`super.m()`). A superclass this run does not
	/// print composes the assumed crate that owns it (D-JDK, cf. {@link TypeMapper.isJdk}).
	private void composeSupers() {
		for (RustItem item : registry.allItems()) {
			if (!(item.java instanceof ClassOrInterfaceDeclaration d) || d.isInterface() || item.resolved == null)
				continue;
			RustItem first = TypeInfo.supers(item.resolved.asClass(), this)
				.stream()
				.findFirst()
				.orElse(null);
			if (first != null) {
				item.fields.addFirst(new BaseFieldInfo(first));
				continue;
			}
			Optional<ResolvedClassDeclaration> sup = TypeInfo.superclass(item.resolved.asClass());
			if (sup.isPresent() && !sup.get()
				.getQualifiedName()
				.equals("java.lang.Object") && typeMapper.isJdk(sup.get().getQualifiedName()))
				item.fields.addFirst(new BaseFieldInfo(sup.get().getQualifiedName()));
		}
	}

	/// D-MUT: a method that calls a `&mut self` method through `this` — an implied
	/// or explicit `this` receiver, or one of the class's own fields — must itself
	/// take `&mut self`. Each pass follows one call edge, so repeat until nothing
	/// changes; that also makes the result independent of declaration order and
	/// covers indirect mutation (see {@link RustCalls.selfCalls}).
	private void propagateSelfMut() {
		boolean changed = true;
		while (changed) {
			changed = false;
			for (FunctionInfo method : registry.allMethods()) {
				if (method.params().isMutSelf())
					continue;
				for (ResolvedMethodDeclaration call : method.calls().selfCalls) {
					FunctionInfo callee = registry.method(call);
					if (callee != null && callee.params().isMutSelf()) {
						method.params().mutateSelf();
						changed = true;
						break;
					}
				}
			}
		}
	}

	/// Finds the generated package a Java package path names, matching {@link RustPackage#id} exactly.
	/// The path has to be the module spelling a run writes its directories in (`nodeTypes`
	/// -> `node_types`, cf. {@link Java2Rust.packageId}): an id is built from the module names on
	/// disk, so the Java spelling never matches a camelCased package. The match stays exact because
	/// a shallow one roots a `use` line at a package the import does not name (cf.
	/// {@link RustImport}); the module a type was printed in sits below its package, which is
	/// what the use line's own type segments name.
	public @Nullable RustPackage locate(@NonNull String packageId) {
		for (RustJar crate : crates) {
			RustPackage pkg = crate.lib.locate(packageId);
			if (pkg != null)
				return pkg;
		}
		return null;
	}

	public void addMavenDependency(String maven) throws Exception {
		String[] components = maven.split(":", 4);
		if (components.length != 3)
			throw new Exception("Invalid maven dependency string '" + maven + "'");
		String[] path = components[0].split("\\.");
		Path resolved = Paths.get(System.getProperty("user.home"), ".m2")
			.resolve("repository", path)
			.resolve(components[1], components[2]);
		Path sources = resolved.resolve(components[1] + "-" + components[2] + "-sources.jar");

		if (Files.exists(sources)) {
			addSourceZip(maven, components[1], sources.toRealPath());
			return;
		}
		System.out.println("\tCould not locate sources jar");

		Path jar = resolved.resolve(components[1] + "-" + components[2] + ".jar");
		if (!Files.exists(jar))
			throw new Exception("Could not locate '%s' at '%s'".formatted(maven, jar));
		System.out.println("\tRegistered jar");
		solvers.add(new JarTypeSolver(jar.toRealPath()));
	}

	public void addSourceZip(String id, String name, Path path) throws IOException {
		// A unit inside the jar is addressed as <jar path>/<entry>; the log shortens it to
		// <jar file name>/<entry> (see {@link Diagnostics.sourceRoot}).
		diagnostics.sourceRoot(path);
		SourceZip zip = new SourceZip(path, parserConfiguration);
		SourceZipTypeSolver solver = new SourceZipTypeSolver(zip);
		solvers.add(solver);

		System.out.println("\tParsing sources jar...");
		solver.parseIfNecessary();
		for (Path file : solver.paths)
			System.out.printf("\t%s\n", file);
		System.out.printf("\tParsed %s source files%n", solver.paths.size());
		System.out.printf("\tRegistered %s types%n", solver.types.size());

		RustJar jar = RustJar.sources(id, name, zip, diagnostics, parserConfiguration);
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
			src.toPath(),
			diagnostics,
			parserConfiguration);
		if (directories.contains(src))
			return;
		addJar(jar);
		diagnostics.sourceRoot(input.toPath());
		if (!addItem(src, jar, jar.lib))
			return;
		System.out.printf("\tParsed %s source files%n", jar.units.size());
	}

	public long numberOfTasksToAnalyze() {
		return this.crates.size();
	}

	public void generate(Path output, AnalysisResult analysis) throws IOException {
		Map<Path, String> files = new LinkedHashMap<>();
		for (RustJar jar : crates) {
			// D-PATH: a printed type path is rooted at `crate` only for its own crate.
			registry.printing = jar.name;
			for (Map.Entry<Path, String> file : jar.outputPlan().files().entrySet()) {
				Path destination = Path.of(jar.name).resolve(file.getKey()).normalize();
				if (files.putIfAbsent(destination, file.getValue()) != null)
					throw new IllegalStateException("Output path collision: " + destination);
			}
		}
		for (Map.Entry<Path, String> file : files.entrySet()) {
			Path destination = output.resolve(file.getKey());
			Files.createDirectories(destination.getParent());
			Files.writeString(destination, file.getValue());
		}
		writeDiagnostics(output);
	}

	public void generate(Path output) throws IOException {
		generate(output, new AnalysisResult(
			PreanalysisResult.snapshot(crates, registry.allItems()),
			List.copyOf(registry.allMethods())));
	}

	/// Writes the collected diagnostics into `stderr.log`, beside the generated
	/// crates, so a run's errors can be reviewed after its stderr is gone.
	public void writeDiagnostics(Path output) throws IOException {
		Files.createDirectories(output);
		Files.writeString(output.resolve(Diagnostics.LOG_FILE), diagnostics.log());
	}

	public String describe(Expression expr) {
		return describe(expr, false);
	}

	/// Describe an expression at a site that declares a slice (`&[T]`, the model's array type):
	/// the expression prints `&[…; N]`. {@link FieldInfo} and {@link StaticInfo} know their own
	/// declared type, so they pass that here; inside a body the sites set the flag themselves.
	public String describe(Expression expr, boolean sliceSite) {
		if (expr == null)
			return "";
		RustVisitor visitor = new RustVisitor(this);
		visitor.sliceSite = sliceSite;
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

	private boolean addSubItem(File input, RustJar jar, RustPackage parentModule) {
		String moduleName = FilenameUtils.removeExtension(input.getName());
		RustPackage module = parentModule.submodule(moduleName, RustVisibility.PUB);
		boolean added = addItem(input, jar, module);
		if (!added)
			module.delete();
		return added;
	}

	private boolean addItem(File input, RustJar jar, RustPackage module) {
		File[] children = input.listFiles();
		if (children == null) {
			if (input.getPath().endsWith(".java")) {
				try {
					jar.add(input.toPath(), module);
				} catch (IOException e) {
					diagnostics.errorEveryTime("Couldn't add unit to jar: %s".formatted(e));
				}
				return true;
			}
			return false;
		}

		boolean containsSource = false;
		for (File file : children)
			if (addSubItem(file, jar, module))
				containsSource = true;
		if (containsSource)
			directories.add(input);
		return true;
	}
}
