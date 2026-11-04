package java2rust;

import com.github.javaparser.ast.ImportDeclaration;

import java.util.StringJoiner;

public final class RustImport {
	public final ImportDeclaration java;

	public final RustPackage module;
	public final String path;
	/// The crate containing the imported items.
	private RustJar crate;

	public RustImport(ImportDeclaration java, RustPackage mod) {
		this.java = java;
		this.module = mod;
		// Keyword collisions are escaped per segment (`type.Holder` -> `r#type::Holder`).
		StringJoiner segments = new StringJoiner("::");
		for (String segment : java.getNameAsString().split("\\."))
			segments.add(Java2Rust.escapeKeyword(segment));
		path = segments.toString();
	}

	public void analyze(JavaTranspiler transpiler) {
		RustPackage pkg = transpiler.locate(java.getName());
		if (pkg != null)
			crate = pkg.crate;
	}

	public String toString(RustJar crate) {
		String root;
		if (this.crate == null)
			//Note: We're assuming this was obtained via reflection
			return "use %s;".formatted(path);
		if (crate == this.crate)
			root = "crate";
		else
			root = this.crate.name;
		return "use %s::%s;".formatted(root, path);
	}

	@Override
	public String toString() {
		return "use %s;".formatted(path);
	}
}
