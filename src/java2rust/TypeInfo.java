package java2rust;

import com.github.javaparser.ast.CompilationUnit;
import com.github.javaparser.ast.NodeList;
import com.github.javaparser.ast.body.ClassOrInterfaceDeclaration;
import com.github.javaparser.ast.body.EnumDeclaration;
import com.github.javaparser.ast.body.RecordDeclaration;
import com.github.javaparser.ast.expr.Expression;
import com.github.javaparser.ast.type.Type;
import com.github.javaparser.resolution.declarations.ResolvedClassDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedTypeParameterDeclaration;
import com.github.javaparser.resolution.types.ResolvedReferenceType;
import org.jspecify.annotations.Nullable;

import java.util.*;
import java.util.function.Supplier;

/// Type-level analysis data for a {@link RustItem}, attached to (and read
/// from) the item's Java AST node. Computed once by {@link #analyze} and
/// rendered later by {@link RustRender}.
public class TypeInfo {
	/// Generic type parameters (`<T extends U>` → `<T: U>`).
	public final RustTyParams typarams = new RustTyParams();
	/// The methods that form a class's own trait.
	public final List<MethodInfo> ownTraitMethods = new ArrayList<>();
	/// `impl <T> for <This>` blocks for the superclass chain + own trait.
	public final List<String> traitImpls = new ArrayList<>();
	/// Supertrait paths (interface `extends` clause / direct superclass).
	public final List<String> supertraits = new ArrayList<>();
	/// Interface type parameters, rendered.
	public final List<String> typeParams = new ArrayList<>();
	/// Pre-rendered `impl … for … {}` blocks for implemented interfaces.
	public final List<String> impls = new ArrayList<>();
	/// Problems encountered while resolving implemented interfaces.
	public final List<String> implProblems = new ArrayList<>();
	/// Enum variant names (PascalCase), in source order.
	public final List<String> constants = new ArrayList<>();
	/// Per-constant constructor args, aligned with {@link #constants}.
	public final List<List<Expression>> constantArgs = new ArrayList<>();
	/// Per-constant rendered arg values, aligned with {@link #constants}.
	public final List<List<String>> argValues = new ArrayList<>();
	/// The trait for a class's own methods, pre-rendered — present only when
	/// the class participates in a class hierarchy (extends, or is extended).
	public @Nullable String ownTrait;
	/// True when the Java declaration separates the enum's constants from
	/// the members with a `;` (the AST drops it; recovered from the source).
	public boolean semicolon;

	/// Registers an enum constant (unit variant) with its constructor args.
	public void constant(String name, NodeList<Expression> args) {
		constants.add(Java2Rust.toPascalCase(name));
		constantArgs.add(args);
	}

	/// Runs this item's type-level analysis. The item's statics, methods,
	/// and fields must have been analyzed already.
	public void analyze(RustItem item, JavaTranspiler transpiler) {
		if (item.java instanceof ClassOrInterfaceDeclaration d) {
			if (d.isInterface())
				analyzeInterface(item, d, transpiler);
			else
				analyzeClass(item, transpiler);
		} else if (item.java instanceof EnumDeclaration d) {
			analyzeEnum(item, transpiler);
		} else if (item.java instanceof RecordDeclaration d) {
			analyzeRecord(item, transpiler);
		}
	}

	private void analyzeInterface(
		RustItem item,
		ClassOrInterfaceDeclaration decl,
		JavaTranspiler transpiler
	) {
		// Supertraits from the `extends` clause.
		for (Type t : decl.getExtendedTypes()) {
			try {
				ResolvedReferenceType ref = t.resolve().asReferenceType();
				supertraits.add(transpiler.typeMapper.typeName(ref, item.module));
			} catch (RuntimeException | StackOverflowError e) {
				transpiler.diagnostics.error(
					"Cannot resolve this supertrait: %s".formatted(
						Diagnostics.reason(e)), t);
				supertraits.add("/* Java */ %s".formatted(t));
			}
		}

		for (ResolvedTypeParameterDeclaration param : item.resolved.asInterface()
			.getTypeParameters()) {
			try {
				if (!param.isBounded()) {
					typeParams.add(param.getName());
					continue;
				}
				StringBuilder sb = new StringBuilder();
				sb.append(param.getName());
				sb.append(": ");
				StringJoiner bounds = new StringJoiner("+");
				for (var bound : param.getBounds())
					bounds.add(transpiler.typeMapper.describe(bound.getType(), item.module));
				sb.append(bounds);
				typeParams.add(sb.toString());
			} catch (RuntimeException | StackOverflowError e) {
				transpiler.diagnostics.error("Cannot resolve the bounds of type parameter '%s': %s".formatted(
					param.getName(),
					Diagnostics.reason(e)));
				typeParams.add(param.getName());
			}
		}
	}

	private void analyzeClass(RustItem item, JavaTranspiler transpiler) {
		typarams.analyze(item.resolved.asClass(), transpiler, item.module);
		analyzeTrait(item, transpiler);
		analyzeImplementedInterfaces(item, () -> item.resolved.asClass().getAllInterfaces(), transpiler);
	}

	private void analyzeEnum(RustItem item, JavaTranspiler transpiler) {
		for (List<Expression> args : constantArgs) {
			List<String> rendered = new ArrayList<>();
			for (Expression arg : args)
				rendered.add(transpiler.describe(arg));
			argValues.add(rendered);
		}
	}

	private void analyzeRecord(RustItem item, JavaTranspiler transpiler) {
		// Records do implement interfaces; getAllInterfaces is javaparser's own stub for a
		// record declaration (it returns null, while its neighbour getInterfaces walks the
		// declaration's implemented types), so the blocks went missing without any diagnostic.
		typarams.analyze(item.resolved.asRecord(), transpiler, item.module);
		analyzeImplementedInterfaces(item, () -> item.resolved.asRecord().getInterfaces(), transpiler);
	}

	/// Resolving a class or record's implemented-interface list may fail as a whole; the
	/// individual entries are then handled by {@link #analyzeImpls}.
	private void analyzeImplementedInterfaces(
		RustItem item,
		Supplier<List<ResolvedReferenceType>> interfaces,
		JavaTranspiler transpiler
	) {
		try {
			analyzeImpls(item, interfaces.get(), transpiler);
		} catch (RuntimeException | StackOverflowError e) {
			transpiler.diagnostics.error(
				"Cannot resolve the interfaces this type implements: %s".formatted(Diagnostics.reason(
					e)), item.java);
		}
	}

	/// D-T9-1: emit `trait <Name>` when the class declares instance methods and
	/// participates in a hierarchy (extends, or is extended); plus one
	/// `impl <T> for <This>` block per trait in the chain + the own trait.
	private void analyzeTrait(RustItem item, JavaTranspiler transpiler) {
		// D-T12-1: nested classes flatten to top-level structs; the implicit
		// enclosing-class hierarchy is dropped (no own trait, no impl-for).
		if (nested((ClassOrInterfaceDeclaration) item.java))
			return;
		List<RustItem> supers = supers(item.resolved.asClass(), transpiler);
		List<MethodInfo> own = ownTraitMethods(item, supers);
		if (instanceMethods(item).isEmpty() || (supers.isEmpty() && !extendedBy(item, transpiler)))
			return;
		// Supertraits: the direct superclass only, and only if it has instance methods.
		if (!supers.isEmpty() && !instanceMethods(supers.get(0)).isEmpty()) {
			RustItem superclass = supers.get(0);
			supertraits.add(superclass.resolved == null ? superclass.implPath() : transpiler.typeMapper.describe(
				superclass.resolved,
				item.module));
		}
		this.ownTraitMethods.addAll(own);
		// Class traits render bodyless with no blank lines between methods and
		// no comment; they have no fields or type parameters of their own.
		ownTrait = RustRender.renderTrait(
			item.name,
			item.visibility,
			supertraits,
			List.of(),
			List.of(),
			own,
			null,
			true);
		// impl-for blocks: ancestors (farthest first), then the own trait.
		List<RustItem> chain = new ArrayList<>(supers);
		Collections.reverse(chain);
		for (RustItem a : chain) {
			List<MethodInfo> methods = ownTraitMethods(a, supers(a.resolved.asClass(), transpiler));
			if (!methods.isEmpty())
				traitImpls.add(implFor(a, item, methods, supers, transpiler));
		}
		traitImpls.add(implFor(item, item, own, supers, transpiler));
	}

	/// Resolves implemented interfaces to pre-rendered `impl … for … {}`
	/// blocks; unresolvable ones are recorded as problems.
	private void analyzeImpls(
		RustItem item,
		@Nullable List<ResolvedReferenceType> implemented,
		JavaTranspiler transpiler
	) {
		if (implemented == null)
			return;
		for (ResolvedReferenceType i : implemented) {
			try {
				impls.add("impl%s %s for %s%s {}".formatted(
					typarams.toBounds(),
					transpiler.typeMapper.describe(i, item.module),
					item.name,
					typarams.toImpl()));
			} catch (RuntimeException | StackOverflowError e) {
				transpiler.diagnostics.error(
					"Cannot resolve this implemented interface: %s".formatted(Diagnostics.reason(e)),
					item.java);
				implProblems.add(Diagnostics.reason(e));
			}
		}
	}

	/// D-T12-1: true for member (in a class/enum/record body) or local
	/// (in a method body) class declarations — i.e. not a top-level decl.
	private static boolean nested(ClassOrInterfaceDeclaration d) {
		return !(d.getParentNode().orElse(null) instanceof CompilationUnit);
	}

	/// The superclass chain, nearest first: `java.lang.Object` excluded, only
	/// registered class items — the same chain a subclass composes as `base` fields,
	/// so a field access can count the `base` hops with it.
	public static List<RustItem> supers(ResolvedClassDeclaration decl, JavaTranspiler transpiler) {
		List<RustItem> list = new ArrayList<>();
		Optional<ResolvedClassDeclaration> sup = superclass(decl);
		while (sup.isPresent() && !sup.get().getQualifiedName().equals("java.lang.Object")) {
			RustItem item = transpiler.registry.item(sup.get().getId());
			if (!(item != null && item.java instanceof ClassOrInterfaceDeclaration d) || d.isInterface())
				break;
			list.add(item);
			sup = superclass(sup.get());
		}
		return list;
	}

	/// The methods that form a class's own trait: its declared instance
	/// methods that do not override a superclass method.
	private static List<MethodInfo> ownTraitMethods(RustItem c, List<RustItem> chain) {
		List<MethodInfo> list = new ArrayList<>();
		for (MethodInfo m : instanceMethods(c)) {
			boolean override = chain.stream()
				.anyMatch(s -> instanceMethods(s).stream()
					.anyMatch(p -> p.java.getNameAsString().equals(m.java.getNameAsString())));
			if (!override)
				list.add(m);
		}
		return list;
	}

	/// Instance (non-static) declared methods.
	private static List<MethodInfo> instanceMethods(RustItem item) {
		List<MethodInfo> list = new ArrayList<>();
		for (FunctionInfo m : item.methods)
			if (m instanceof MethodInfo rm && !rm.java.isStatic())
				list.add(rm);
		return list;
	}

	/// True if some other class in the same package extends this one (transitively).
	private boolean extendedBy(RustItem item, JavaTranspiler transpiler) {
		for (RustItem other : item.module.items()) {
			if (other == item)
				continue;
			if (other.java instanceof ClassOrInterfaceDeclaration d && !d.isInterface()) {
				// D-T12-1: a nested class's implicit link to its enclosing class
				// does not count as a subclass.
				if (nested(d))
					continue;
				Optional<ResolvedClassDeclaration> sup = superclass(other.resolved.asClass());
				while (sup.isPresent()) {
					if (sup.get().getId().equals(item.id()))
						return true;
					sup = superclass(sup.get());
				}
			}
		}
		return false;
	}

	/// One `impl <T> for <S>` block; each trait method is resolved to the
	/// nearest override in this class's chain.
	private static String implFor(
		RustItem traitOwner,
		RustItem item,
		List<MethodInfo> traitMethods,
		List<RustItem> supers,
		JavaTranspiler transpiler
	) {
		String traitName = traitOwner.resolved == null ? traitOwner.implPath() : transpiler.typeMapper.describe(
			traitOwner.resolved,
			item.module);
		StringJoiner body = new StringJoiner(
			"\n",
			"impl %s for %s {\n".formatted(traitName, item.name),
			"\n}");
		// The body is rendered for the struct implementing the trait: an inherited
		// field is reached through that struct’s `base` chain.
		for (MethodInfo m : traitMethods)
			body.add("\t" + RustItem.reindent(nearest(m, item, supers).toImplMethod(
				transpiler,
				item)));
		return body.toString();
	}

	/// The direct superclass declaration (`java.lang.Object` may still match). Shared
	/// with {@link JavaTranspiler.composeSupers}, which needs it for a superclass this run
	/// does not print at all (D-JDK: an assumed crate owns it).
	static Optional<ResolvedClassDeclaration> superclass(ResolvedClassDeclaration c) {
		return c.getSuperClass()
			.flatMap(t -> t.getTypeDeclaration().map(d -> (ResolvedClassDeclaration) d));
	}

	/// The nearest non-static declared version of a method in this class's chain.
	private static MethodInfo nearest(MethodInfo m, RustItem item, List<RustItem> supers) {
		String javaName = m.java.getNameAsString();
		MethodInfo self = find(item, javaName);
		if (self != null)
			return self;
		for (RustItem s : supers) {
			MethodInfo p = find(s, javaName);
			if (p != null)
				return p;
		}
		return m;
	}

	private static MethodInfo find(RustItem c, String javaName) {
		for (MethodInfo m : instanceMethods(c))
			if (m.java.getNameAsString().equals(javaName))
				return m;
		return null;
	}
}
