use javaparser_core::com::github::javaparser::ParserConfiguration;
use javaparser_core::com::github::javaparser::StaticJavaParser;
use javaparser_core::com::github::javaparser::ast::expr::Expression;
use javaparser_core::com::github::javaparser::ast::expr::Name;
use javaparser_core::com::github::javaparser::ast::stmt::Statement;
use javaparser_core::com::github::javaparser::symbolsolver::JavaSymbolSolver;
use javaparser_core::com::github::javaparser::symbolsolver::resolution::typesolvers::CombinedTypeSolver;
use javaparser_core::com::github::javaparser::symbolsolver::resolution::typesolvers::JarTypeSolver;
use javaparser_core::com::github::javaparser::symbolsolver::resolution::typesolvers::ReflectionTypeSolver;
use javaparser_core::com::github::javaparser::utils::SourceZip;
use crate::javaparser::SourceZipTypeSolver;
use commons_lang3::org::apache::commons::io::FilenameUtils;
use commons_lang3::org::jspecify::annotations::Nullable;
use java::io::File;
use java::io::IOException;
use java::nio::file::Files;
use java::nio::file::Path;
use java::nio::file::Paths;
use java::util;

pub struct JavaTranspiler {
	diagnostics: java2rust::diagnostics::Diagnostics,
	registry: java2rust::name_registry::NameRegistry,
	type_mapper: java2rust::type_mapper::TypeMapper,
	crates: Vec<java2rust::rust_jar::RustJar>,
	solver: /* Unsolved symbol : JavaSymbolSolver */ JavaSymbolSolver,
	external_type_solver: java2rust::transpiler_type_solver::TranspilerTypeSolver,
	solvers: /* Unsolved symbol : CombinedTypeSolver */ CombinedTypeSolver,
	directories: HashSet</* Java */ java::io::File /**/>,
}

impl JavaTranspiler {
	pub fn new() -> java2rust::java_transpiler::JavaTranspiler {
		self::solver = JavaSymbolSolver::new(self.solvers);
		self.solvers.set_exception_handler(CombinedTypeSolver.ExceptionHandlers.IGNORE_ALL);
		self.solvers.add(ReflectionTypeSolver::new());
		self.external_type_solver = TranspilerTypeSolver::new(self);
		self.solvers.add(self.external_type_solver);
	}

	pub fn locate(&self, name: &mut com::github::javaparser::ast::expr::name::Name) -> java2rust::rust_package::RustPackage {
		while true {
			for crate_ in self.crates {
				let path: String = name.as_string();
				let pkg: RustPackage = crate_.lib.locate(path);
				if pkg != null {
					return pkg;
				}
			}
			let qualifier: Optional<Name> = name.get_qualifier();
			if qualifier.isEmpty() {
				unimplemented!();
			}
			name = qualifier.get();
		}
	}

	pub fn add_maven_dependency(&self, maven: String) /* thrown(java.lang.Exception) */ {
		let components: [String; _] = maven.split(":", 4);
		if components.length != 3 {
			return Err(Exception::new(format!("Invalid maven dependency string '{maven}'")));
		}
		let path: [String; _] = components[0].split("\\.");
		let resolved: Path = Paths::get(&System::getProperty("user.home"), ".m2").resolve("repository", path).resolve(components[1], components[2]);
		let sources: Path = resolved.resolve(format!("{a0 = components[1]}-{a1 = components[2]}-sources.jar")).toRealPath();
		if Files::exists(sources) {
			self.add_source_zip(maven, components[1], sources);
			return;
		}
		System::out.println("\tCould not locate sources jar");
		let jar: Path = resolved.resolve(format!("{a0 = components[1]}-{a1 = components[2]}.jar")).toRealPath();
		if !Files::exists(jar) {
			return Err(Exception::new(&"Could not locate '%s' at '%s'".formatted(maven, jar)));
		}
		System::out.println("\tRegistered jar");
		self.solvers.add(JarTypeSolver::new(jar));
	}

	pub fn add_source_zip(&self, id: String, name: String, path: &/* Java */ java::nio::file::Path /**/) /* thrown(java.io.IOException) */ {
		let zip: SourceZip = SourceZip::new(path, &StaticJavaParser::get_parser_configuration());
		let solver: SourceZipTypeSolver = SourceZipTypeSolver::new(zip);
		self.solvers.add(solver);
		System::out.println("\tParsing sources jar...");
		solver.parse_if_necessary()?;
		for file in solver.paths {
			System::out.printf("\t%s\n", file);
		}
		System::out.printf("\tParsed %s source files%n", &solver.paths.size());
		System::out.printf("\tRegistered %s types%n", &solver.types.size());
		let jar: RustJar = RustJar::sources(id, name, zip);
		self.add_jar(jar);
	}

	pub fn add_jar(&self, jar: &java2rust::rust_jar::RustJar) {
		//TODO: ensure preliminary visits are made?
		self.crates.add(jar);
	}

	pub fn add_source_directory(&self, input: &/* Java */ java::io::File /**/) {
		let src: File = input.toPath().resolve("src").toFile();
		let jar: RustJar = RustJar::new(&input.getAbsolutePath(), &FilenameUtils.remove_extension(&input.getName()), &src.toPath());
		self.add_jar(jar);
		if self.directories.contains(src) {
			return;
		}
		if !self.add_item(src, src, jar, jar.lib) {
			return;
		}
		System::out.printf("\tParsed %s source files%n", &jar.units.size());
	}

	pub fn add_source_code(&self, filename: String, code: String) {
		if self.crates.isEmpty() {
			self.crates.add(RustJar::new("test", "test", &Path::of("test")));
		}
		let jar: RustJar = self.crates.getFirst();
		jar.add_source_code(&Path::of(filename), jar.lib, code);
	}

	pub fn add_script(&self, filename: String, code: String) {
		if self.crates.isEmpty() {
			self.crates.add(RustJar::new("test", "test", &Path::of("test")));
		}
		let jar: RustJar = self.crates.getFirst();
		jar.add_source_code(&Path::of(filename), jar.lib, code);
	}

	pub fn number_of_tasks_to_analyze(&self) -> i64 {
		return self.crates.size();
	}

	pub fn preanalyze(&self) {
		self.external_type_solver.reload();
		//TODO: Also build id-to-module cache? for import resolution
		for jar in self.crates {
			jar.preanalyze(self);
		}
	}

	pub fn analyze(&self) {
		for jar in self.crates {
			jar.analyze(self);
		}
	//TODO: infer dependencies between crates?
	}

	pub fn generate(&self, output: &/* Java */ java::nio::file::Path /**/) /* thrown(java.io.IOException) */ {
		for jar in self.crates {
			jar.generate(output);
		}
	}

	/// /// Runs the full pipeline (preanalyze + analyze) on a single Java source
	/// /// string and returns the generated Rust. Shared by the JUnit test harness
	/// /// and the `tests` CLI subcommand so there is one implementation of the
	/// /// "transpile one snippet" path.
	pub fn transpile(java: String, language_level: &LanguageLevel) -> String {
		let transpiler: JavaTranspiler = JavaTranspiler::new();
		let config: ParserConfiguration = ParserConfiguration::new();
		config.set_language_level(language_level);
		config.set_symbol_resolver(transpiler::solver);
		StaticJavaParser::set_configuration(config)?;
		transpiler.add_source_code("test.java", java);
		transpiler.preanalyze();
		transpiler.analyze();
		let sb: StringBuilder = StringBuilder::new();
		let crate_: RustJar = transpiler.crates.getFirst();
		for unit in crate_.units {
			if crate_.units.size() > 1 {
				sb.append("// ");
				sb.append(unit.path);
			}
			sb.append("\n");
			sb.append(unit);
			sb.append("\n");
		}
		return sb.toString().trim();
	}

	pub fn describe(&self, expr: &com::github::javaparser::ast::expr::expression::Expression) -> String {
		if expr == null {
			return "";
		}
		let visitor: RustVisitor = RustVisitor::new(self);
		expr.accept(visitor, null);
		return visitor.to_string();
	}

	pub fn describe(&self, stmt: &com::github::javaparser::ast::stmt::statement::Statement, method: &java2rust::function_info::FunctionInfo) -> String {
		if stmt == null {
			return "";
		}
		let visitor: RustVisitor = RustVisitor::new(self);
		visitor.method = method;
		if method != null {
			visitor.item = method.item();
		}
		stmt.accept(visitor, null);
		return visitor.to_string();
	}

	fn add_sub_item(&self, input: &/* Java */ java::io::File /**/, root: &/* Java */ java::io::File /**/, jar: &java2rust::rust_jar::RustJar, parent_module: &java2rust::rust_package::RustPackage) -> bool {
		let module_name: String = FilenameUtils.remove_extension(&input.getName());
		let module: RustPackage = parent_module.submodule(module_name, RustVisibility::java2rust::rust_visibility::RustVisibility::PUB);
		let added: bool = self.add_item(input, root, jar, module);
		if !added {
			module.delete();
		}
		return added;
	}

	fn add_item(&self, input: &/* Java */ java::io::File /**/, root: &/* Java */ java::io::File /**/, jar: &java2rust::rust_jar::RustJar, module: &java2rust::rust_package::RustPackage) -> bool {
		let children: [File; _] = input.listFiles();
		if children == null {
			if input.getPath().endsWith(".java") {
				let r0 = 'try0: {
					jar.add(&input.toPath(), module);
					break 'try0 Ok(());
				};
				match r0 {
					Err(e @ IOException) => {
						System::err.printf("Couldn't add unit to jar: %s\n", e);
					},
					Err(_) => (),
					Ok(_) => (),
				}
				return true;
			}
			return false;
		}
		let mut contains_source: bool = false;
		for file in children {
			if self.add_sub_item(file, root, jar, module) {
				contains_source = true;
			}
		}
		if contains_source {
			self.directories.add(input);
		}
		return true;
	}
}