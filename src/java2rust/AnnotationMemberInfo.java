package java2rust;

import com.github.javaparser.ast.body.AnnotationMemberDeclaration;
import com.github.javaparser.ast.body.TypeDeclaration;

import java.util.List;

/// An annotation member (`String value()` in `@interface X { String value(); }`), printed as a
/// trait method. javaparser keeps annotation members in their own {@link AnnotationMemberDeclaration}:
/// it is not a {@link MethodDeclaration}, so {@link DeclVisitor#visit(MethodDeclaration, Object)} never
/// builds a {@link MethodInfo} for one and an annotation's trait body had nothing to print. The
/// member is abstract, never generic and takes no parameters, so {@link render} only reads the
/// return type — from the member's own type node, which is inside the parsed unit and therefore
/// still resolves (the same reason {@link ComponentFieldInfo} reads a record component's type there).
public class AnnotationMemberInfo extends FunctionInfo {
	public final AnnotationMemberDeclaration java;

	public AnnotationMemberInfo(RustItem item, AnnotationMemberDeclaration java) {
		super(
			item,
			id(java),
			Java2Rust.escapeKeyword(Java2Rust.camelCaseToSnakeCase(java.getNameAsString())),
			RustVisibility.INFERRED,
			// An instance member of the trait: implementations get a receiver, there is no
			// static annotation member.
			new RustParams(RustSelf.REF, List.of()));
		this.java = java;
	}

	/// The qualified-signature shape a resolved zero-argument method has
	/// (`<declaring type>.<name>()`), so the id follows the same convention
	/// {@link MethodInfo}'s id gets from the solver.
	private static String id(AnnotationMemberDeclaration java) {
		TypeDeclaration<?> ty = ((TypeDeclaration<?>) java.getParentNode().get()).asTypeDeclaration();
		return "%s.%s()".formatted(ty.getFullyQualifiedName().orElse(ty.getNameAsString()), java.getNameAsString());
	}

	@Override
	protected void render(JavaTranspiler transpiler) {
		try {
			returnType = java.getType().isVoidType()
				? ""
				: " -> %s".formatted(transpiler.typeMapper.describe(java.getType()));
		} catch (Throwable e) {
			returnType = "";
			transpiler.diagnostics.error("Cannot analyze this annotation member: %s".formatted(Diagnostics.reason(e)), java);
		}
		// `int id() default 3;` — the value is a fact about the source, and Rust traits have no
		// default a method can carry, so the signature is printed without it and the drop is reported.
		if (java.getDefaultValue().isPresent())
			transpiler.diagnostics.error(
				"An annotation member's default value: Rust traits have no default, so it is dropped", java);
	}

	@Override
	boolean isStatic() {
		return false;
	}

	@Override
	public String toString() {
		// An abstract trait entry: no `pub` (a trait body's visibility comes from the trait), no body.
		return "fn " + name + typarams + params + returnType + ";";
	}
}
