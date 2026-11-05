package java2rust;

import com.github.javaparser.ast.ImportDeclaration;
import org.jspecify.annotations.Nullable;

import java.util.StringJoiner;

public final class RustImport {
	public final ImportDeclaration java;

	public final RustPackage module;
	public final String path;
	/// The generated package whose module path this use walks, null when the crates have no
	/// package matching what the import asks for (see {@link packageId}).
	private @Nullable RustPackage pkg;
	/// Whether the import names the JDK — whose crate is assumed, never generated (D-JDK,
	/// cf. {@link TypeMapper.isJdk}).
	private boolean jdk;
	/// The run's stderr collector, kept from {@link analyze} so the dangling-use report can
	/// name the import it came from.
	private Diagnostics diagnostics;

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
		diagnostics = transpiler.diagnostics;
		// {@link JavaTranspiler.locate} matches a package id exactly, so this import's own package
		// was printed only when the crates hold one with that name — an ancestor of it is not
		// enough. The id is the module spelling a run writes, which is how {@link packageId}
		// spells the package the source asked for. An import that asks for no package (`import
		// Foo;`, a default-package static import) has no module path to check.
		String head = packageId();
		pkg = head == null ? null : transpiler.locate(head);
		jdk = transpiler.typeMapper.isJdk(java.getNameAsString());
	}

	/// How many segments of the import name sit below its package: the type — plus its member for
	/// a static import — while `import a.b.*;` names the package itself and `import static a.b.T.*;`
	/// stops at the type.
	private int below() {
		return java.isAsterisk() ? (java.isStatic() ? 1 : 0) : (java.isStatic() ? 2 : 1);
	}

	/// The package this import asks for, in the module spelling a run would have written it as
	/// (cf. {@link RustPackage#id}), null when it asks for none: everything below the package is
	/// a type — plus its member for a static import — while `import a.b.*;` names the package
	/// itself and `import static a.b.T.*;` stops at the type.
	private @Nullable String packageId() {
		String[] segments = java.getNameAsString().split("\\.");
		if (segments.length <= below())
			return null;
		StringJoiner head = new StringJoiner(".");
		for (int at = 0; at < segments.length - below(); at++)
			head.add(segments[at]);
		return Java2Rust.packageId(head.toString());
	}

	/// The segments the import adds below its package: the type — and its member for a static
	/// import — each escaped when it collides with a Rust keyword.
	private String tail() {
		String[] segments = java.getNameAsString().split("\\.");
		StringJoiner tail = new StringJoiner("::");
		for (int at = segments.length - below(); at < segments.length; at++)
			tail.add(Java2Rust.escapeKeyword(segments[at]));
		return tail.toString();
	}

	public String toString(RustJar crate) {
		if (jdk || packageId() == null)
			// The JDK crate is assumed and mirrors Java package names (D-JDK, cf.
			// {@link TypeMapper.isJdk}); an import that asks for no package has nothing to root.
			// Either way the line is the path the source wrote.
			return "use %s;".formatted(path);
		if (pkg == null) {
			// A `use` of a package this run never printed cannot resolve in Rust either: the
			// dependency was registered for solving only (`--maven` with no `-sources.jar`), or the
			// crates hold only an ancestor of the package it asks for — commons_lang3's
			// `org` behind `import org.jspecify.annotations.NonNull`, since {@link JavaTranspiler.locate}
			// matches a package id exactly. Comment the line out and let stderr say which
			// package the run is missing.
			diagnostics.error("no package %s in this run".formatted(packageId()), java);
			return "// %s  // no such package in this run".formatted("use %s;".formatted(path));
		}
		// D-PATH: root the line at the package this run actually wrote — {@link RustPackage#path}
		// inside its own crate, {@link RustPackage#absolute} from another one — so the module
		// segments are the names on disk (`nodeTypes` -> `node_types`), not the Java spelling the
		// import literal carries. An on-demand import stops at the package it names.
		String rooted = crate == pkg.crate ? pkg.path : pkg.absolute;
		return java.isAsterisk()
			? "use %s;".formatted(rooted)
			: "use %s::%s;".formatted(rooted, tail());
	}

	@Override
	public String toString() {
		return "use %s;".formatted(path);
	}
}
