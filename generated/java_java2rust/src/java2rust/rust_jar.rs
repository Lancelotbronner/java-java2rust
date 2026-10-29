use javaparser_core::com::github::javaparser::JavaParser;
use javaparser_core::com::github::javaparser::StaticJavaParser;
use javaparser_core::com::github::javaparser::utils::SourceZip;
use commons_lang3::org::apache::commons::io::FilenameUtils;
use commons_lang3::org::jspecify::annotations::NonNull;
use java::io::IOException;
use java::nio::file::Files;
use java::nio::file::Path;
use java::util::ArrayList;
use java::util::List;

pub struct RustJar {
	id: String,
	name: String,
	path: /* Java */ java::nio::file::Path /**/,
	units: Vec<java2rust::rust_unit::RustUnit>,
	lib: java2rust::rust_package::RustPackage,
	main: java2rust::rust_package::RustPackage,
}

impl RustJar {
	pub fn new(id: String, name: String, path: &/* Java */ java::nio::file::Path /**/) -> java2rust::rust_jar::RustJar {
		self.id = id;
		self.name = Java2Rust::camel_case_to_snake_case(name).replace("-", "_");
		self.path = path;
		self.lib = RustPackage::new(self.name, null, RustVisibility::java2rust::rust_visibility::RustVisibility::INFERRED, self);
		self.main = RustPackage::new(self.name, null, RustVisibility::java2rust::rust_visibility::RustVisibility::INFERRED, self);
	}

	/// /// Parses a source jar, creating units for each source file within.
	pub fn sources(id: String, name: String, jar: &com::github::javaparser::utils::source_zip::SourceZip) -> java2rust::rust_jar::RustJar {
		let crate_: RustJar = RustJar::new(id, name, &jar.get_zip_path());
		jar.set_parser_configuration(&StaticJavaParser::get_parser_configuration())?;
		jar.parse(|relative_zip_entry_path, result| {
			let mut pkg: RustPackage = crate_.lib;
			for trunk in relative_zip_entry_path {
				pkg = pkg.submodule(&FilenameUtils.remove_extension(&trunk.toFile().getName()), RustVisibility::java2rust::rust_visibility::RustVisibility::PUB);
			}
			let unit: RustUnit = RustUnit::new(crate_, &jar.get_zip_path().resolve(relative_zip_entry_path), pkg, result);
			crate_.units.add(unit);
		} as Callback)?;
		return crate_;
	}

	/// /// Adds a new unit to this jar.
	pub fn add(&self, path: &/* Java */ java::nio::file::Path /**/, pkg: &java2rust::rust_package::RustPackage) /* thrown(java.io.IOException) */ {
		self.units.add(RustUnit::new(self, pkg, path));
	}

	pub fn add_source_code(&self, path: &/* Java */ java::nio::file::Path /**/, pkg: &java2rust::rust_package::RustPackage, code: String) /* thrown(java.lang.AssertionError) */ {
		let parser: JavaParser = JavaParser::new(&StaticJavaParser::get_parser_configuration());
		let unit: RustUnit = RustUnit::new(self, path, pkg, &parser.parse(code)?);
		unit.source = code;
		self.units.add(unit);
	}

	pub fn add_script(&self, path: &/* Java */ java::nio::file::Path /**/, pkg: &java2rust::rust_package::RustPackage, code: String) /* thrown(java.lang.AssertionError) */ {
		let parser: JavaParser = JavaParser::new(&StaticJavaParser::get_parser_configuration());
		let unit: RustUnit = RustUnit::new(self, path, pkg, &parser.parse(code)?);
		unit.source = code;
		self.units.add(unit);
	}

	//TODO: The transpiler will directly parse source Jars and Java files into CompilationUnit and go through DeclVisitor.
	// Then the analysis can be made on the workspace as a whole.
	// Then the Rust hierarchy will be written to files.
	pub fn preanalyze(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) {
		for unit in self.units {
			unit.preanalyze(transpiler);
		}
	}

	pub fn analyze(&self, transpiler: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.UnsupportedOperationException) */ {
		self.lib.analyze(transpiler)?;
		self.main.analyze(transpiler)?;
	}

	pub fn generate(&self, path: &/* Java */ java::nio::file::Path /**/) /* thrown(java.io.IOException) */ {
		let crate_: Path = path.resolve(self.name);
		let src: Path = crate_.resolve("src");
		Files::createDirectories(src);
		if !self.lib.is_empty() {
			self.lib.generate(src);
		}
		if !self.main.is_empty() {
			self.main.generate(src);
		}
		//TODO: version, metadata, dependencies, etc.
		Files::writeString(&crate_.resolve("Cargo.toml"), &self.cargo());
	}

	pub fn cargo(&self) -> String {
		return r#"
		[package]
		name = "%s"
		version = "0.1.0"
		edition = "2024"
		
		[dependencies]
		"#.formatted(self.name);
	}
}