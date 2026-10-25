package java2rust;

import com.github.javaparser.ast.CompilationUnit;
import com.github.javaparser.ast.body.ClassOrInterfaceDeclaration;
import com.github.javaparser.ast.expr.Expression;
import com.github.javaparser.ast.type.Type;
import com.github.javaparser.resolution.declarations.ResolvedClassDeclaration;
import org.jspecify.annotations.Nullable;

import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Optional;
import java.util.StringJoiner;

public class RustClass extends RustItem {
	public final ClassOrInterfaceDeclaration java;
	public final ResolvedClassDeclaration resolved;
	public final List<RustField> fields = new ArrayList<>();
	public final RustImpls impls;
	public final RustTyParams typarams = new RustTyParams();
	/// The trait for this class's own methods — present only when the class
	/// participates in a class hierarchy (extends, or is extended).
	public @Nullable RustInterface ownTrait;
	/// `impl <Trait> for <This>` blocks for the superclass chain + own trait.
	private final List<String> traitImpls = new ArrayList<>();
	private List<RustClass> supers = List.of();

	RustClass(
		String name,
		RustPackage module,
		ClassOrInterfaceDeclaration java,
		ResolvedClassDeclaration resolved,
		RustVisibility visibility
	) {
		super(name, module, visibility);
		this.java = java;
		this.resolved = resolved;
		impls = new RustImpls(this, typarams);
		// D7: superclass fields are flattened into this struct (DeclVisitor),
		// there is no `base` field.
	}

	@Override
	public void analyze(JavaTranspiler transpiler) {
		super.analyze(transpiler);
		for (RustField field : fields)
			field.analyze(transpiler, this);
		typarams.analyze(resolved, transpiler);
		analyzeTrait(transpiler);
		impls.analyze(resolved, transpiler);
	}

	/// Instance (non-static) declared methods.
	private static List<RustMethod> instanceMethods(RustClass c) {
		List<RustMethod> list = new ArrayList<>();
		for (IRustFunction m : c.methods)
			if (m instanceof RustMethod rm && !rm.java.isStatic())
				list.add(rm);
		return list;
	}

	/// The superclass chain, nearest first (`java.lang.Object` excluded).
	private List<RustClass> supers(JavaTranspiler transpiler) {
		return supers(resolved, transpiler);
	}

	private static List<RustClass> supers(ResolvedClassDeclaration decl, JavaTranspiler transpiler) {
		List<RustClass> list = new ArrayList<>();
		Optional<ResolvedClassDeclaration> sup = superclass(decl);
		while (sup.isPresent() && !sup.get().getQualifiedName().equals("java.lang.Object")) {
			RustItem item = transpiler.item(sup.get().getId());
			if (item instanceof RustClass c)
				list.add(c);
			else
				break;
			sup = superclass(sup.get());
		}
		return list;
	}

	/// True if some other class in the same package extends this one (transitively).
	private boolean extendedBy(JavaTranspiler transpiler) {
		for (RustItem other : module.items()) {
			if (!(other instanceof RustClass c) || c == this || c.java == null)
				continue;
			// D-T12-1: a nested class's implicit link to its enclosing class
			// does not count as a subclass.
			if (nested(c.java))
				continue;
			Optional<ResolvedClassDeclaration> sup = superclass(c.resolved);
			while (sup.isPresent()) {
				if (sup.get().getId().equals(id()))
					return true;
				sup = superclass(sup.get());
			}
		}
		return false;
	}

	/// The direct superclass declaration (`java.lang.Object` may still match).
	private static Optional<ResolvedClassDeclaration> superclass(ResolvedClassDeclaration c) {
		return c.getSuperClass()
			.flatMap(t -> t.getTypeDeclaration().map(d -> (ResolvedClassDeclaration) d))
			.filter(d -> d instanceof ResolvedClassDeclaration);
	}

	/// D-T12-1: true for member (in a class/enum/record body) or local
	/// (in a method body) class declarations — i.e. not a top-level decl.
	private static boolean nested(ClassOrInterfaceDeclaration d) {
		return !(d.getParentNode().orElse(null) instanceof CompilationUnit);
	}

	/// D-T9-1: emit `trait <Name>` when the class declares instance methods and
	/// participates in a hierarchy (extends, or is extended); plus one
	/// `impl <T> for <This>` block per trait in the chain + the own trait.
	private void analyzeTrait(JavaTranspiler transpiler) {
		// D-T12-1: nested classes flatten to top-level structs; the implicit
		// enclosing-class hierarchy is dropped (no own trait, no impl-for).
		if (nested(java))
			return;
		supers = supers(transpiler);
		List<RustMethod> own = ownTraitMethods(this, supers);
		if (instanceMethods(this).isEmpty() || (supers.isEmpty() && !extendedBy(transpiler)))
			return;
		RustInterface t = new RustInterface(name, module, java, null, visibility, false);
		t.methods.addAll(own);
		ownTrait = t;
		// Supertraits: the direct superclass only, and only if it has instance methods.
		if (!supers.isEmpty() && !instanceMethods(supers.get(0)).isEmpty())
			t.supertraits.add(supers.get(0).implPath());
		// impl-for blocks: ancestors (farthest first), then the own trait.
		List<RustClass> chain = new ArrayList<>(supers);
		Collections.reverse(chain);
		for (RustClass a : chain) {
			List<RustMethod> methods = ownTraitMethods(a, supers(a.resolved, transpiler));
			if (!methods.isEmpty())
				traitImpls.add(implFor(a, methods));
		}
		traitImpls.add(implFor(this, own));
	}

	/// The methods that form a class's own trait: its declared instance
	/// methods that do not override a superclass method.
	private static List<RustMethod> ownTraitMethods(RustClass c, List<RustClass> chain) {
		List<RustMethod> list = new ArrayList<>();
		for (RustMethod m : instanceMethods(c)) {
			boolean override = chain.stream().anyMatch(s ->
				instanceMethods(s).stream()
					.anyMatch(p -> p.java.getNameAsString().equals(m.java.getNameAsString())));
			if (!override)
				list.add(m);
		}
		return list;
	}

	/// One `impl <T> for <S>` block; each trait method is resolved to the
	/// nearest override in this class's chain.
	private String implFor(RustClass traitOwner, List<RustMethod> traitMethods) {
		StringJoiner body = new StringJoiner(
			"\n", "impl %s for %s {\n".formatted(traitOwner.implPath(), name), "\n}");
		for (RustMethod m : traitMethods)
			body.add("\t" + reindent(nearest(m).toImplMethod()));
		return body.toString();
	}

	/// The nearest non-static declared version of a method in this class's chain.
	private RustMethod nearest(RustMethod m) {
		String javaName = m.java.getNameAsString();
		RustMethod self = find(this, javaName);
		if (self != null)
			return self;
		for (RustClass s : supers) {
			RustMethod p = find(s, javaName);
			if (p != null)
				return p;
		}
		return m;
	}

	private static RustMethod find(RustClass c, String javaName) {
		for (RustMethod m : instanceMethods(c))
			if (m.java.getNameAsString().equals(javaName))
				return m;
		return null;
	}

	@Override
	public String id() {
		return resolved.getId();
	}

	public String path() {
		return "%s::%s".formatted(module.path, name);
	}

	/// Creates and returns a new field.
	public RustField field(String name, Type type, @Nullable Expression initializer) {
		RustField field = new RustField(name, type, initializer);
		fields.add(field);
		return field;
	}

	private String commentPrefix() {
		String comment = Java2Rust.renderComment(java.getComment().orElse(null));
		return comment.isEmpty() ? "" : comment + "\n";
	}

	@Override
	public String toString() {
		StringBuilder sb = new StringBuilder();
		sb.append(commentPrefix());
		if (ownTrait != null)
			sb.append(ownTrait).append("\n\n");
		sb.append(visibility);
		sb.append("struct ");
		sb.append(name);
		sb.append(typarams);

		if (fields.isEmpty())
			sb.append(';');
		else {
			sb.append(" {\n");
			for (RustField field : fields) {
				sb.append('\t');
				sb.append(field);
				sb.append(",\n");
			}
			sb.append('}');
		}

		// Chain impl-for blocks: after the struct, before the inherent impl.
		for (String block : traitImpls)
			sb.append("\n\n").append(block);

		StringJoiner impl = new StringJoiner(
			"\n\n",
			"\n\nimpl%s %s {\n".formatted(typarams, name),
			"\n}");
		impl.setEmptyValue("");
		for (RustStatic field : statics)
			impl.add("\t" + reindent(field.toString()));
		for (IRustFunction method : methods)
			// Own-trait instance methods live in the impl-for blocks.
			if (ownTrait == null || !(method instanceof RustMethod m && !m.java.isStatic()))
				impl.add("\t" + reindent(method.toString()));
		sb.append(impl);

		if (!impls.isEmpty()) {
			sb.append("\n\n");
			sb.append(impls);
		}

		return sb.toString();
	}
}
