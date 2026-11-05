use javaparser_core::com::github::javaparser::java_parser::JavaParser;
use javaparser_core::com::github::javaparser::static_java_parser::StaticJavaParser;
use javaparser_core::com::github::javaparser::utils::source_zip::SourceZip;
// use org::apache::commons::io::FilenameUtils;  // no such package in this run
// use org::jspecify::annotations::NonNull;  // no such package in this run
use java::io::IOException;
use java::nio::file::Files;
use java::nio::file::Path;
use java::util::ArrayList;
use java::util::List;

pub struct RustJar {
	id: java::lang::String,
	name: java::lang::String,
	path: java::nio::file::Path,
	units: java::util::List,
	lib: crate::java2rust::rust_package::RustPackage,
	main: crate::java2rust::rust_package::RustPackage,
	diagnostics: crate::java2rust::diagnostics::Diagnostics,
}

impl RustJar {
	pub fn new(id: &java::lang::String, name: &java::lang::String, path: &java::nio::file::Path, diagnostics: &crate::java2rust::diagnostics::Diagnostics) -> crate::java2rust::rust_jar::RustJar {
		let mut self_ = RustJar {
			id: null,
			name: null,
			path: null,
			units: null,
			lib: null,
			main: null,
			diagnostics: null,
		};

		self_.id = id;
		self_.name = Java2Rust::camel_case_to_snake_case(name).replace("-", "_");
		self_.path = path;
		self_.diagnostics = diagnostics;
		self_.lib = RustPackage::new(self_.name, null, crate::java2rust::rust_visibility::RustVisibility::INFERRED, self_);
		self_.main = RustPackage::new(self_.name, null, crate::java2rust::rust_visibility::RustVisibility::INFERRED, self_);
		self_
	}

	/// /// Parses a source jar, creating units for each source file within.
	pub fn sources(id: &java::lang::String, name: &java::lang::String, jar: &javaparser_core::com::github::javaparser::utils::source_zip::SourceZip, diagnostics: &crate::java2rust::diagnostics::Diagnostics) -> crate::java2rust::rust_jar::RustJar {
		let r#crate: RustJar = RustJar::new(id, name, &jar.get_zip_path(), diagnostics);
		jar.set_parser_configuration(&StaticJavaParser::get_parser_configuration())?;
		jar.parse(|relative_zip_entry_path, result| {
			let mut pkg: RustPackage = r#crate.lib;
			for trunk in relative_zip_entry_path {
				pkg = pkg.submodule(&FilenameUtils.remove_extension(&trunk.toFile().getName()), crate::java2rust::rust_visibility::RustVisibility::PUB);
			}
			let unit: RustUnit = RustUnit::new(r#crate, &jar.get_zip_path().resolve(relative_zip_entry_path), pkg, result);
			r#crate.units.add(unit);
		} as Callback)?;
		return r#crate;
	}

	/// /// Adds a new unit to this jar.
	pub fn add(&self, path: &java::nio::file::Path, pkg: &crate::java2rust::rust_package::RustPackage) /* thrown(java.io.IOException) */ {
		self.units.add(RustUnit::new(self, pkg, path));
	}

	pub fn add_source_code(&self, path: &java::nio::file::Path, pkg: &crate::java2rust::rust_package::RustPackage, code: &java::lang::String) /* thrown(java.lang.AssertionError) */ {
		let parser: JavaParser = JavaParser::new(&StaticJavaParser::get_parser_configuration());
		let unit: RustUnit = RustUnit::new(self, path, pkg, &parser.parse(code)?);
		unit.source = code;
		self.units.add(unit);
	}

	pub fn add_script(&self, path: &java::nio::file::Path, pkg: &crate::java2rust::rust_package::RustPackage, code: &java::lang::String) /* thrown(java.lang.AssertionError) */ {
		let parser: JavaParser = JavaParser::new(&StaticJavaParser::get_parser_configuration());
		let unit: RustUnit = RustUnit::new(self, path, pkg, &parser.parse(code)?);
		unit.source = code;
		self.units.add(unit);
	}

	//TODO: The transpiler will directly parse source Jars and Java files into CompilationUnit and go through DeclVisitor.
	// Then the analysis can be made on the workspace as a whole.
	// Then the Rust hierarchy will be written to files.
	pub fn preanalyze(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		for unit in self.units {
			unit.preanalyze(transpiler);
		}
	}

	pub fn analyze_members(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		self.lib.analyze_members(transpiler);
		self.main.analyze_members(transpiler);
	}

	pub fn analyze_types(&mut self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		self.lib.analyze_types(transpiler);
		self.main.analyze_types(transpiler);
	}

	pub fn generate(&self, path: &java::nio::file::Path) /* thrown(java.io.IOException) */ {
		let r#crate: Path = path.resolve(self.name);
		let src: Path = r#crate.resolve("src");
		Files::createDirectories(src);
		if !self.lib.is_empty() {
			self.lib.generate(src);
		}
		if !self.main.is_empty() {
			self.main.generate(src);
		}
		//TODO: version, metadata, dependencies, etc.
		Files::writeString(&r#crate.resolve("Cargo.toml"), &self.cargo());
	}

	pub fn cargo(&self) -> java::lang::String {
		return r#"
		[package]
		name = "%s"
		version = "0.1.0"
		edition = "2024"
		
		[dependencies]
		"#.formatted(self.name);
	}
}