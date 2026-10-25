package java2rust;

import com.github.javaparser.ast.expr.Expression;
import com.github.javaparser.ast.type.Type;
import com.github.javaparser.resolution.types.ResolvedType;
import org.jspecify.annotations.Nullable;

public class RustField {
	//TODO: modifiers
	public final String name;
	public final @Nullable Type javaType;
	public final @Nullable ResolvedType resolvedType;
	public final @Nullable Expression javaInitializer;
	public String rustType;
	public String rustInitializer;

	RustField(String name, @Nullable Type javaType, @Nullable Expression javaInitializer) {
		this.name = Java2Rust.escapeKeyword(Java2Rust.camelCaseToSnakeCase(name));
		this.javaType = javaType;
		this.resolvedType = null;
		this.javaInitializer = javaInitializer;
	}

	RustField(String name, @Nullable ResolvedType resolvedType) {
		this.name = Java2Rust.escapeKeyword(Java2Rust.camelCaseToSnakeCase(name));
		this.javaType = null;
		this.resolvedType = resolvedType;
		this.javaInitializer = null;
	}

	public void analyze(JavaTranspiler transpiler, RustItem item) {
		//TODO: use item's module to shorten the type via the imports
		//TODO: that means the transpiler needs something that can convert a type to an ID path?
		if (resolvedType != null)
			rustType = transpiler.describe(resolvedType);
		else if (javaType != null)
			rustType = transpiler.describe(javaType);
		if (javaInitializer != null)
			rustInitializer = transpiler.describe(javaInitializer);
	}

	@Override
	public String toString() {
		String type = rustType == null
			? (javaType != null ? javaType.toString() : "/* Java */")
			: rustType;
		String initializer = rustInitializer == null ? (javaInitializer == null ? null : javaInitializer.toString()) : rustInitializer;
		if (initializer == null)
			return "%s: %s".formatted(name, type);
		return "%s: %s = %s".formatted(name, type, initializer);
	}
}
