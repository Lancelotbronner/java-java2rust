use javaparser_core::com::github::javaparser::ast::ImportDeclaration;
use java::util::StringJoiner;

pub struct RustImport {
	java: javaparser_core::com::github::javaparser::ast::import_declaration::ImportDeclaration,
	module: crate::java2rust::rust_package::RustPackage,
	path: java::lang::String,
	r#crate: crate::java2rust::rust_jar::RustJar,
}

impl RustImport {
	pub fn new(java: &javaparser_core::com::github::javaparser::ast::import_declaration::ImportDeclaration, r#mod: &crate::java2rust::rust_package::RustPackage) -> crate::java2rust::rust_import::RustImport {
		self.java = java;
		self.module = r#mod;
		// Keyword collisions are escaped per segment (`type.Holder` -> `r#type::Holder`).
		let segments: StringJoiner = StringJoiner::new("::");
		for segment in java.get_name_as_string().split("\\.") {
			segments.add(&Java2Rust::escape_keyword(segment));
		}
		self.path = segments.toString();
	}

	pub fn analyze(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		let pkg: RustPackage = transpiler.locate(&self.java.get_name());
		if pkg != null {
			self.r#crate = pkg.crate;
		}
	}

	pub fn to_string(&self, r#crate: &crate::java2rust::rust_jar::RustJar) -> java::lang::String {
		let mut root: String;
		if self.crate == null {
			//Note: We're assuming this was obtained via reflection
			return "use %s;".formatted(self.path);
		}
		if r#crate == self.crate {
			root = "crate";
		}else {root = self.crate.name;
		}
		return "use %s::%s;".formatted(root, self.path);
	}

	pub fn to_string(&self) -> java::lang::String {
		return "use %s;".formatted(self.path);
	}
}