package java2rust;

import java.util.StringJoiner;

/// D-T12-2: an anonymous class expression flattened to a top-level
/// `struct Anon;` plus an inherent `impl` block. The base type's hierarchy
/// and interfaces are not modeled (no traits or impl-for blocks).
public class RustAnonClass extends RustClass {
	public RustAnonClass(String name, RustPackage module) {
		super(name, module, null, null, RustVisibility.INFERRED);
	}

	@Override
	public String id() {
		return "anon::" + name;
	}

	@Override
	public void analyze(JavaTranspiler transpiler) {
		for (RustStatic field : statics)
			field.analyze(transpiler, this);
		for (IRustFunction method : methods)
			method.analyze(transpiler, this);
	}

	@Override
	public String toString() {
		StringBuilder sb = new StringBuilder("struct ").append(name).append(";\n");
		if (methods.isEmpty())
			return sb.toString();
		StringJoiner impl = new StringJoiner(
			"\n\n", "\nimpl %s {\n".formatted(name), "\n}");
		for (IRustFunction method : methods)
			impl.add("\t" + reindent(method.toString()));
		sb.append(impl);
		return sb.toString();
	}
}
