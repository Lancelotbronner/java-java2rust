package java2rust;

import com.github.javaparser.ast.body.VariableDeclarator;
import com.github.javaparser.ast.expr.Expression;
import com.github.javaparser.quality.NotNull;

/// An instance (non-static) struct/enum field, stored on its
/// {@link VariableDeclarator} node.
public class FieldInfo {
	/// The Java field declarator this field is stored on.
	public final VariableDeclarator java;
	/// The Rust name of this field.
	public final String name;
	public String rustType;
	public String rustInitializer;

	FieldInfo(VariableDeclarator java) {
		this.java = java;
		this.name = Java2Rust.escapeKeyword(Java2Rust.camelCaseToSnakeCase(java.getNameAsString()));
	}

	public void analyze(JavaTranspiler transpiler) {
		//TODO: use item's module to shorten the type via the imports
		//TODO: that means the transpiler needs something that can convert a type to an ID path?
		rustType = transpiler.typeMapper.describe(java.getType());
		Expression initializer = java.getInitializer().orElse(null);
		if (initializer != null && !isCallInitializer(initializer))
			rustInitializer = transpiler.describe(initializer);
	}

	/// D3: call initializers (factory calls like `java.util.List.of("a")`
	/// and object creation) are dropped because Rust struct fields have no
	/// default values. Lambda/method-reference/literal initializers still
	/// print (e.g. `s: Supplier = || "x"`).
	private static boolean isCallInitializer(@NotNull Expression e) {
		return e.isMethodCallExpr() || e.isObjectCreationExpr();
	}

	@Override
	public String toString() {
		String type = rustType != null ? rustType : java.getType().toString();
		Expression initializer = java.getInitializer().orElse(null);
		if (initializer == null || isCallInitializer(initializer))
			return "%s: %s".formatted(name, type);
		String init = rustInitializer == null ? initializer.toString() : rustInitializer;
		return "%s: %s = %s".formatted(name, type, init);
	}
}
