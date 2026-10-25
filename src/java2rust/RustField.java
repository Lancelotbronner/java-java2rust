package java2rust;

import com.github.javaparser.ast.expr.Expression;
import com.github.javaparser.ast.type.Type;
import com.github.javaparser.quality.NotNull;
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
		if (javaInitializer != null && !isCallInitializer(javaInitializer))
			rustInitializer = transpiler.describe(javaInitializer);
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
		String type = rustType != null
			? rustType
			: (javaType != null ? javaType.toString() : "/* Java */");
		if (javaInitializer == null || isCallInitializer(javaInitializer))
			return "%s: %s".formatted(name, type);
		String initializer = rustInitializer == null ? javaInitializer.toString() : rustInitializer;
		return "%s: %s = %s".formatted(name, type, initializer);
	}
}
