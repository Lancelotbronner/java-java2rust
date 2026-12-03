package java2rust;

import com.github.javaparser.ast.body.BodyDeclaration;
import com.github.javaparser.ast.body.InitializerDeclaration;
import com.github.javaparser.ast.body.TypeDeclaration;

/// Info for an `InitializerDeclaration` (static block), stored on the node
/// (see {@link RustData}).
public class InitInfo extends FunctionInfo {
	public final InitializerDeclaration java;

	public InitInfo(RustItem item, InitializerDeclaration java) {
		super(item, id(java), "init", RustVisibility.INFERRED, RustParams.EMPTY);
		this.java = java;
	}

	private static String id(InitializerDeclaration java) {
		TypeDeclaration<?> ty = ((BodyDeclaration<?>) (java.getParentNode()
			.get())).asTypeDeclaration();
		return ty.getFullyQualifiedName().orElse(ty.getNameAsString());
	}

	@Override
	boolean isStatic() {
		return java.isStatic();
	}

	/// Renders the body through the transpiler, so a reader of {@link toString} sees the model's
	/// own call shapes rather than raw Java (`X.class` — `java::lang::class_of::<T>()`,
	/// `new X()` — `<T>::new(…)`), and reports the block itself as the construct Rust cannot
	/// express: there is no initializer block, so the statements could never run (a module-level
	/// `static` of D-CONST is not an assignable binding, and a function standing in for the block
	/// would have no caller).
	@Override
	protected void render(JavaTranspiler transpiler) {
		try {
			body = transpiler.describe(java.getBody(), this);
		} catch (RuntimeException | StackOverflowError e) {
			body = "";
			transpiler.diagnostics.error(
				"Cannot analyze this initializer: %s".formatted(Diagnostics.reason(e)), java);
		}
		transpiler.diagnostics.error("%s initializer block: Rust has no equivalent, so its body is commented out".formatted(
				java.isStatic() ? "A static" : "An instance"),
			java);
	}

	/// The block's own line plus the translated body, every line commented. The reason differs by
	/// form: a static block's writes belong in the declaring field's `const`/`static` initializer
	/// (D-CONST), an instance block's in the constructor's struct literal.
	@Override
	public String toString() {
		final String commented = RustItem.commented("init %s".formatted(body));
		final String reason = java.isStatic() ? "Rust has no static initializer" : "Rust has no instance initializer, so its writes belong in the constructor";
		final int at = commented.indexOf('\n');
		return at < 0 ? "%s  // %s".formatted(
			commented,
			reason) : "%s  // %s%s".formatted(
			commented.substring(0, at),
			reason,
			commented.substring(at));
	}
}
