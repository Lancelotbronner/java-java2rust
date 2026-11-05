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
	}

	/// The value a constructor's struct literal gives this field: its initializer when that
	/// prints, otherwise Java's own default for the type - `false` for a boolean, `0` for a
	/// number or a char (a Rust `u16`), the model's `null` for a reference. See {@link
	/// ConstructorInfo}, which renders a literal before the fields are analyzed - hence the
	/// local fallback for the type.
	String defaultValue(JavaTranspiler transpiler) {
		final Expression initializer = java.getInitializer().orElse(null);
		if (initializer != null && !isCallInitializer(initializer)) {
			if (rustInitializer == null) {
				// An array field is declared `&[T]`, so its value in the constructor's struct
				// literal prints as a reference (cf. RustVisitor's `sliceSite`). The type is read
				// locally: a constructor renders its literal before the fields are analyzed.
				final String type = rustType != null ? rustType : transpiler.typeMapper.describe(java.getType());
				rustInitializer = transpiler.describe(initializer, type.startsWith("&["));
			}
			return rustInitializer;
		}
		String type = rustType != null ? rustType : transpiler.typeMapper.describe(java.getType());
		return javaDefault(type);
	}

	/// Java's zero value for a field whose initializer cannot print.
	private static String javaDefault(String rustType) {
		return switch (rustType) {
			case "bool" -> "false";
			case "i8", "i16", "u16", "i32", "i64", "f32", "f64" -> "0";
			default -> "null";
		};
	}

	/// D3: a call initializer (a factory call like `java.util.List.of("a")` or an object
	/// creation) has no printable Rust form, so {@link defaultValue} falls back to Java's
	/// own default; a lambda/method-reference/literal initializer prints there (a
	/// `Supplier` field fed `|| "x"` in the constructor's literal).
	private static boolean isCallInitializer(@NotNull Expression e) {
		return e.isMethodCallExpr() || e.isObjectCreationExpr();
	}

	/// A struct field is only `name: type`: a Rust field cannot carry a default value
	/// (`error[E0658]: default values on fields are experimental`). Its value lives in the
	/// constructor's struct literal instead - see {@link defaultValue}; a class with no
	/// constructor prints no literal, so its initializer lands nowhere.
	@Override
	public String toString() {
		String type = rustType != null ? rustType : java.getType().toString();
		return "%s: %s".formatted(name, type);
	}
}
