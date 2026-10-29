package java2rust;

import com.github.javaparser.ast.body.Parameter;

public class RustParam {
	public final Parameter java;
	public boolean isMutable;
	public final String name;
	private String type;
	private boolean needsRef;
	private boolean isArray;
	private final boolean isVarArgs;
	private String cache;

	public RustParam(Parameter java) {
		this.java = java;
		name = Java2Rust.escapeKeyword(Java2Rust.camelCaseToSnakeCase(java.getNameAsString()));
		isVarArgs = java.isVarArgs();
	}

	public void analyze(JavaTranspiler transpiler) {
		if (isVarArgs) {
			// A varargs parameter `T... xs` is a slice of the component type.
			type = "&[" + transpiler.typeMapper.describe(java.getType()) + "]";
		} else {
			type = transpiler.typeMapper.describe(java.getType());
		}
		needsRef = transpiler.typeMapper.needsRef(java.getType().resolve());
		isArray = java.getType().isArrayType() || isVarArgs;
		cache = toRust();
	}

	private String toRust() {
		StringBuilder sb = new StringBuilder();
		if (isArray) {
			// describe(int[]) returns &[T]; for mutable, transform to &mut [T]
			String refType = (isMutable && type.startsWith("&"))
				? "&mut " + type.substring(1)
				: type;
			sb.append(name).append(": ").append(refType);
		} else if (needsRef) {
			// Non-array reference types: name: &Type or name: &mut Type
			sb.append(name).append(": ");
			if (isMutable)
				sb.append("&mut ");
			else
				sb.append("&");
			sb.append(type);
		} else {
			// Value types (primitives, JDK-mapped): mut name: Type
			if (isMutable)
				sb.append("mut ");
			sb.append(name).append(": ").append(type);
		}
		return sb.toString();
	}

	@Override
	public String toString() {
		if (cache == null)
			cache = toRust();
		return cache;
	}
}
