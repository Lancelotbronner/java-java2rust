use javaparser_core::com::github::javaparser::ast::ImportDeclaration;
// use org::jspecify::annotations::Nullable;  // no such package in this run
use java::util::StringJoiner;

pub struct RustImport {
	java: javaparser_core::com::github::javaparser::ast::import_declaration::ImportDeclaration,
	module: crate::java2rust::rust_package::RustPackage,
	path: java::lang::String,
	pkg: crate::java2rust::rust_package::RustPackage,
	jdk: bool,
	diagnostics: crate::java2rust::diagnostics::Diagnostics,
}

impl RustImport {
	pub fn new(java: &javaparser_core::com::github::javaparser::ast::import_declaration::ImportDeclaration, r#mod: &crate::java2rust::rust_package::RustPackage) -> crate::java2rust::rust_import::RustImport {
		let mut self_ = RustImport {
			java: null,
			module: null,
			path: null,
			pkg: null,
			jdk: false,
			diagnostics: null,
		};

		self_.java = java;
		self_.module = r#mod;
		// Keyword collisions are escaped per segment (`type.Holder` -> `r#type::Holder`).
		let segments: StringJoiner = StringJoiner::new("::");
		for segment in java.get_name_as_string().split("\\.") {
			segments.add(&Java2Rust::escape_keyword(segment));
		}
		self_.path = segments.toString();
		self_
	}

	pub fn analyze(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		self.diagnostics = transpiler.diagnostics;
		// {@link JavaTranspiler.locate} matches a package id exactly, so this import's own package
		// was printed only when the crates hold one with that name — an ancestor of it is not
		// enough. The id is the module spelling a run writes, which is how {@link packageId}
		// spells the package the source asked for. An import that asks for no package (`import
		// Foo;`, a default-package static import) has no module path to check.
		let head: String = self.package_id();
		self.pkg = if head == null { null } else { transpiler.locate(head) };
		self.jdk = transpiler.typeMapper.is_jdk(&self.java.get_name_as_string());
	}

	/// /// How many segments of the import name sit below its package: the type — plus its member for
	/// /// a static import — while `import a.b.*;` names the package itself and `import static a.b.T.*;`
	/// /// stops at the type.
	fn below(&self) -> i32 {
		return if self.java.is_asterisk() { (if self.java.is_static() { 1 } else { 0 }) } else { (if self.java.is_static() { 2 } else { 1 }) };
	}

	/// /// The package this import asks for, in the module spelling a run would have written it as
	/// /// (cf. {@link RustPackage#id}), null when it asks for none: everything below the package is
	/// /// a type — plus its member for a static import — while `import a.b.*;` names the package
	/// /// itself and `import static a.b.T.*;` stops at the type.
	fn package_id(&self) -> java::lang::String {
		let segments: [String; _] = self.java.get_name_as_string().split("\\.");
		if segments.length <= self.below() {
			unimplemented!();
		}
		let head: StringJoiner = StringJoiner::new(".");
		for at in 0..segments.length - self.below() {
			head.add(segments[at]);
		}
		return Java2Rust::package_id(&head.toString());
	}

	/// /// The segments the import adds below its package: the type — and its member for a static
	/// /// import — each escaped when it collides with a Rust keyword.
	fn tail(&self) -> java::lang::String {
		let segments: [String; _] = self.java.get_name_as_string().split("\\.");
		let tail: StringJoiner = StringJoiner::new("::");
		for at in segments.length - self.below()..segments.length {
			tail.add(&Java2Rust::escape_keyword(segments[at]));
		}
		return tail.toString();
	}

	pub fn to_string(&self, r#crate: &crate::java2rust::rust_jar::RustJar) -> java::lang::String {
		if self.jdk || self.package_id() == null {
			// Either way the line is the path the source wrote.
			return "use %s;".formatted(self.path);
		}
		if self.pkg == null {
			// A `use` of a package this run never printed cannot resolve in Rust either: the
			// dependency was registered for solving only (`--maven` with no `-sources.jar`), or the
			// crates hold only an ancestor of the package it asks for — commons_lang3's
			// `org` behind `import org.jspecify.annotations.NonNull`, since {@link JavaTranspiler.locate}
			// matches a package id exactly. Comment the line out and let stderr say which
			// package the run is missing.
			self.diagnostics.error(&"no package %s in this run".formatted(&self.package_id()), self.java);
			return "// %s  // no such package in this run".formatted(&"use %s;".formatted(self.path));
		}
		// D-PATH: root the line at the package this run actually wrote — {@link RustPackage#path}
		// inside its own crate, {@link RustPackage#absolute} from another one — so the module
		// segments are the names on disk (`nodeTypes` -> `node_types`), not the Java spelling the
		// import literal carries. An on-demand import stops at the package it names.
		let rooted: String = if r#crate == self.pkg.crate { self.pkg.path } else { self.pkg.absolute };
		return if self.java.is_asterisk() { "use %s;".formatted(rooted) } else { "use %s::%s;".formatted(rooted, &self.tail()) };
	}

	pub fn to_string(&self) -> java::lang::String {
		return "use %s;".formatted(self.path);
	}
}