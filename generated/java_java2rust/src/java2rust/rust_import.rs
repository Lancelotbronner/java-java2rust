use javaparser_core::com::github::javaparser::ast::ImportDeclaration;

pub struct RustImport {
	java: com::github::javaparser::ast::import_declaration::ImportDeclaration,
	module: java2rust::rust_package::RustPackage,
	path: String,
	crate_: java2rust::rust_jar::RustJar,
}

impl RustImport {
	pub fn new(java: &com::github::javaparser::ast::import_declaration::ImportDeclaration, mod_: &java2rust::rust_package::RustPackage) -> java2rust::rust_import::RustImport {
		self.java = java;
		self.module = mod_;
		self.path = java.get_name_as_string().replace(".", "::");
	}

	pub fn analyze(&mut self, transpiler: &java2rust::java_transpiler::JavaTranspiler) {
		let pkg: RustPackage = transpiler.locate(&self.java.get_name());
		if pkg != null {
			self.crate_ = pkg.crate;
		}
	}

	pub fn to_string(&self, crate_: &java2rust::rust_jar::RustJar) -> String {
		let mut root: String;
		if self.crate == null {
			//Note: We're assuming this was obtained via reflection
			return "use %s;".formatted(self.path);
		}
		if crate_ == self.crate {
			root = "crate";
		}else {root = self.crate.name;
		}
		return "use %s::%s;".formatted(root, self.path);
	}

	pub fn to_string(&self) -> String {
		return "use %s;".formatted(self.path);
	}
}