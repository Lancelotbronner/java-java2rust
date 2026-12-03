use javaparser_core::com::github::javaparser::ast::import_declaration::ImportDeclaration;
// use org::jspecify::annotations::Nullable;  // no such package in this run
use java::util::StringJoiner;

pub struct RustImport {
	java: javaparser_core::com::github::javaparser::ast::import_declaration::ImportDeclaration,
	module: crate::java2rust::rust_package::RustPackage,
	path: java::lang::String,
	pkg: crate::java2rust::rust_package::RustPackage,
	r#type: crate::java2rust::rust_item::RustItem,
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
			r#type: null,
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
		// Registered by preanalysis, so the item exists whenever this run prints the type —
		// including a type nested in a class, whose import names the enclosing class where a package
		// would be (D-T12 flattens that item into the file module beside its owner).
		self.r#type = transpiler.registry.item(&self.type_id());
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

	/// /// The Java id of the type this import names — the name with its member dropped for a static import
	/// /// — used as the {@link NameRegistry} key, null when the import names no type.
	fn type_id(&self) -> java::lang::String {
		/* final */ let drop: i32 = self.below_type();
		if drop < 0 {
			unimplemented!();
		}
		/* final */ let segments: [String; _] = self.java.get_name_as_string().split("\\.");
		let head: StringJoiner = StringJoiner::new(".");
		for at in 0..segments.length - drop {
			head.add(segments[at]);
		}
		return head.toString();
	}

	/// /// How many segments of the import name sit below its package: the type — plus its member for
	/// /// a static import — while `import a.b.*;` names the package itself and `import static a.b.T.*;`
	/// /// stops at the type.
	fn below(&self) -> i32 {
		return if self.java.is_asterisk() { (if self.java.is_static() { 1 } else { 0 }) } else { (if self.java.is_static() { 2 } else { 1 }) };
	}

	/// /// How many segments of the import name sit below the *type* it names: none for a single-type
	/// /// import and for `import static a.b.T.*;`, the member for `import static a.b.T.m;`, and negative
	/// /// for `import a.b.*;`, which names no type at all.
	fn below_type(&self) -> i32 {
		return if self.java.is_asterisk() && !self.java.is_static() { -1 } else { self.below() - 1 };
	}

	pub fn to_string(&self, r#crate: &crate::java2rust::rust_jar::RustJar) -> java::lang::String {
		if self.jdk || self.package_id() == null {
			// Either way the line is the path the source wrote.
			return "use %s;".formatted(self.path);
		}
		if self.r#type != null {
			// The line ends where the type is printed: a run makes a module for every package
			// directory *and* every `.java` file (cf. {@link JavaTranspiler.addSubItem}), and such a
			// package writes a `mod.rs` of `pub mod` lines only, so the package level names no
			// type, while a body already reaches it through {@link NameRegistry}, whose
			// registered name is {@link RustItem#path}. The root follows the same D-PATH rule:
			// `crate` inside the declaring crate, that crate’s name from another. A type nested
			// in a class resolves here too: its import names the enclosing class where a package
			// would be, while D-T12 flattens the item into the file module beside its owner.
			let home: String = if r#crate == self.r#type.module.crate { self.r#type.path() } else { self.r#type.absolute_path() };
			/* final */ let member: String = if self.below_type() <= 0 { "" } else { "::" + self.tail(&self.below_type()) };
			return if self.java.is_asterisk() { "use %s::*;".formatted(home) } else { "use %s%s;".formatted(home, member) };
		}
		if self.pkg == null {
			// A `use` of a package this run never printed cannot resolve in Rust either: the
			// dependency was registered for solving only (`--maven` with no `-sources.jar`), or the
			// crates hold only an ancestor of the package it asks for — commons_lang3's
			// `org` behind `import org.jspecify.annotations.NonNull`, since {@link JavaTranspiler.locate}
			// matches a package id exactly — and no item of that name is registered either, or the
			// branch above would have printed it. Comment the line out and let stderr say which
			// package the run is missing.
			self.diagnostics.error(&"no package %s in this run".formatted(&self.package_id()), self.java);
			return "// %s  // no such package in this run".formatted(&"use %s;".formatted(self.path));
		}
		// Nothing of that name is registered, so fall back to the import’s own segments, D-PATH
		// rooted at the package this run actually wrote — {@link RustPackage#path} inside its own
		// crate, {@link RustPackage#absolute} from another one — so the module segments are the names
		// on disk (`nodeTypes` -> `node_types`), not the Java spelling the import literal carries.
		// An on-demand import of a package stops at that package.
		let rooted: String = if r#crate == self.pkg.crate { self.pkg.path.to_string() } else { self.pkg.absolute.to_string() };
		return if self.java.is_asterisk() { "use %s;".formatted(rooted) } else { "use %s::%s;".formatted(rooted, &self.tail()) };
	}

	/// /// The last {@code count} segments of the import name, each escaped when it collides with a Rust
	/// /// keyword: the segments below its package ({@link below}) or, one fewer, below its type
	/// /// ({@link belowType}).
	fn tail(&self, count: i32) -> java::lang::String {
		let segments: [String; _] = self.java.get_name_as_string().split("\\.");
		let tail: StringJoiner = StringJoiner::new("::");
		for at in segments.length - count..segments.length {
			tail.add(&Java2Rust::escape_keyword(segments[at]));
		}
		return tail.toString();
	}

	/// /// The segments the import adds below its package: the type — and its member for a static
	/// /// import — each escaped when it collides with a Rust keyword.
	fn tail(&self) -> java::lang::String {
		return self.tail(&self.below());
	}

	pub fn to_string(&self) -> java::lang::String {
		return "use %s;".formatted(self.path);
	}
}