package java2rust;

import com.github.javaparser.ast.body.VariableDeclarator;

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
		java.getInitializer().ifPresent(initializer -> rustInitializer = transpiler.describe(
			initializer,
			rustType.startsWith("&[")));
	}

	/// Whether this field carries a Java initializer that becomes a Rust field default.
	boolean hasDefault() {
		return java.getInitializer().isPresent();
	}

	/// The value a constructor's struct literal gives a field without a Java initializer:
	/// Java's own default for the type - `false` for a boolean, `0` for a number or a char
	/// (a Rust `u16`), the model's `null` for a reference.
	String defaultValue(JavaTranspiler transpiler) {
		String type = rustType != null ? rustType : transpiler.typeMapper.describe(java.getType());
		return javaDefault(type);
	}

	/// Java's zero value for a field without a Java initializer.
	static String javaDefault(String rustType) {
		return switch (rustType) {
			case "bool" -> "false";
			case "i8", "i16", "u16", "i32", "i64", "f32", "f64" -> "0";
			default -> "null";
		};
	}

	/// A Rust struct field with its Java initializer, when present.
	String structField() {
		String type = rustType != null ? rustType : java.getType().toString();
		return "%s: %s%s".formatted(name, type, rustInitializer == null ? "" : " = " + rustInitializer);
	}

	/// A bare field declaration, used in places that do not support struct field defaults.
	@Override
	public String toString() {
		String type = rustType != null ? rustType : java.getType().toString();
		return "%s: %s".formatted(name, type);
	}
}
