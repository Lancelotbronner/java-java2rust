use javaparser_core::com::github::javaparser::parser_configuration::ParserConfiguration;
use javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
use javaparser_core::com::github::javaparser::ast::expr::expression::Expression;
use javaparser_core::com::github::javaparser::ast::stmt::statement::Statement;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration;
use javaparser_symbol_solver_core::com::github::javaparser::symbolsolver::java_symbol_solver::JavaSymbolSolver;
use javaparser_symbol_solver_core::com::github::javaparser::symbolsolver::resolution::typesolvers::combined_type_solver::CombinedTypeSolver;
use javaparser_symbol_solver_core::com::github::javaparser::symbolsolver::resolution::typesolvers::jar_type_solver::JarTypeSolver;
use javaparser_symbol_solver_core::com::github::javaparser::symbolsolver::resolution::typesolvers::reflection_type_solver::ReflectionTypeSolver;
use javaparser_core::com::github::javaparser::utils::source_zip::SourceZip;
use crate::javaparser::source_zip_type_solver::SourceZipTypeSolver;
// use org::apache::commons::io::FilenameUtils;  // no such package in this run
// use org::jspecify::annotations::NonNull;  // no such package in this run
// use org::jspecify::annotations::Nullable;  // no such package in this run
use java::io::File;
use java::io::IOException;
use java::nio::file::Files;
use java::nio::file::Path;
use java::nio::file::Paths;
use java::util;

pub struct JavaTranspiler {
	diagnostics: crate::java2rust::diagnostics::Diagnostics,
	parser_configuration: javaparser_core::com::github::javaparser::parser_configuration::ParserConfiguration,
	registry: crate::java2rust::name_registry::NameRegistry,
	type_mapper: crate::java2rust::type_mapper::TypeMapper,
	crates: java::util::List,
	solver: javaparser_symbol_solver_core::com::github::javaparser::symbolsolver::java_symbol_solver::JavaSymbolSolver,
	external_type_solver: crate::java2rust::transpiler_type_solver::TranspilerTypeSolver,
	solvers: javaparser_symbol_solver_core::com::github::javaparser::symbolsolver::resolution::typesolvers::combined_type_solver::CombinedTypeSolver,
	directories: java::util::Set,
}

impl JavaTranspiler {
	pub fn new() -> crate::java2rust::java_transpiler::JavaTranspiler {
		let mut self_ = JavaTranspiler::new(javaparser_core::com::github::javaparser::parser_configuration::LanguageLevel::Java25);
		self_
	}

	pub fn new(language_level: &javaparser_core::com::github::javaparser::parser_configuration::LanguageLevel) -> crate::java2rust::java_transpiler::JavaTranspiler {
		let mut self_ = JavaTranspiler {
			diagnostics: null,
			parser_configuration: null,
			registry: null,
			type_mapper: null,
			crates: null,
			solver: null,
			external_type_solver: null,
			solvers: null,
			directories: null,
		};

		self_.parser_configuration.set_language_level(language_level);
		self_.solver = JavaSymbolSolver::new(self_.solvers);
		self_.solvers.set_exception_handler(javaparser_symbol_solver_core::com::github::javaparser::symbolsolver::resolution::typesolvers::combined_type_solver::IGNORE_ALL);
		self_.solvers.add(ReflectionTypeSolver::new());
		self_.external_type_solver = TranspilerTypeSolver::new(self_);
		self_.solvers.add(self_.external_type_solver);
		self_.parser_configuration.set_symbol_resolver(self_.solver);
		self_
	}

	/// /// Runs the full pipeline (preanalyze + analyze) on a single Java source
	/// /// string and returns the generated Rust. Shared by the JUnit test harness
	/// /// and the `tests` CLI subcommand so there is one implementation of the
	/// /// "transpile one snippet" path.
	pub fn transpile(java: &java::lang::String, language_level: &javaparser_core::com::github::javaparser::parser_configuration::LanguageLevel) -> java::lang::String {
		let transpiler: JavaTranspiler = JavaTranspiler::new(language_level);
		transpiler.add_source_code("test.java", java);
		let preanalysis: PreanalysisResult = transpiler.preanalyze();
		transpiler.analyze(preanalysis);
		let sb: StringBuilder = StringBuilder::new();
		let r#crate: RustJar = transpiler.crates.getFirst();
		transpiler.registry.printing = r#crate.name;
		for unit in r#crate.units {
			if r#crate.units.size() > 1 {
				sb.append("// ");
				sb.append(unit.path);
			}
			sb.append("\n");
			sb.append(unit);
			sb.append("\n");
		}
		return sb.toString().trim();
	}

	pub fn add_source_code(&self, filename: &java::lang::String, code: &java::lang::String) {
		if self.crates.isEmpty() {
			self.crates.add(RustJar::new("test", "test", &Path::of("test"), self.diagnostics, self.parser_configuration));
		}
		let jar: RustJar = self.crates.getFirst();
		jar.add_source_code(&Path::of(filename), jar.lib, code);
	}

	pub fn preanalyze(&self) -> crate::java2rust::preanalysis_result::PreanalysisResult {
		self.external_type_solver.reload();
		//TODO: Also build id-to-module cache? for import resolution
		for jar in self.crates {
			jar.preanalyze(self);
		}
		return PreanalysisResult::snapshot(self.crates, &self.registry.all_items());
	}

	pub fn analyze(&mut self, preanalysis: &crate::java2rust::preanalysis_result::PreanalysisResult) -> crate::java2rust::analysis_result::AnalysisResult {
		self.compose_supers();
		// D-MUT: `&mut self` must be settled before any signature is rendered.
		self.propagate_self_mut();
		// declared after its subclass renders `null` parameters and return types.
		for jar in self.crates {
			// D-PATH: type paths cached while analyzing belong to the crate analyzed.
			self.registry.printing = jar.name;
			jar.analyze_members(self);
		}
		for jar in self.crates {
			// D-PATH: type paths cached while analyzing belong to the crate analyzed.
			self.registry.printing = jar.name;
			jar.analyze_types(self);
		//TODO: infer dependencies between crates?
		}
		return AnalysisResult::new(preanalysis, &List::copyOf(&self.registry.all_methods()));
	}

	pub fn analyze(&mut self) -> crate::java2rust::analysis_result::AnalysisResult {
		return self.analyze(&PreanalysisResult::snapshot(self.crates, &self.registry.all_items()));
	}

	/// /// D7: give every subclass its composed half (`struct A { base: B, … }`,
	/// /// {@link BaseFieldInfo}), which is what both an inherited field read
	/// /// ({@link RustVisitor.baseDepth}) and `super.<member>`
	/// /// ({@link RustVisitor.visit(SuperExpr, Object)}) print through. It runs after every
	/// /// crate is preanalyzed rather than inside {@link JavaPreanalyzer}: while a subclass is visited,
	/// /// a superclass declared later in the crate has no {@link RustItem} — let alone fields —
	/// /// so the half was skipped there and the bodies read a field their struct never declared.
	/// /// A registered class superclass always contributes a half, even one with no fields: an
	/// /// inherited method is still called through it (`super.m()`). A superclass this run does not
	/// /// print composes the assumed crate that owns it (D-JDK, cf. {@link TypeMapper.isJdk}).
	fn compose_supers(&self) /* thrown(java.lang.UnsupportedOperationException) */ {
		for item in self.registry.all_items() {
			if !(java::lang::instance_of::<ClassOrInterfaceDeclaration>(item.java)) || d.is_interface() || item.resolved == null {
				continue;
			}
			let first: RustItem = TypeInfo::supers(&item.resolved.as_class()?, self).stream().findFirst().orElse(null);
			if first != null {
				item.fields.addFirst(BaseFieldInfo::new(first));
				continue;
			}
			let sup: Optional = TypeInfo::superclass(&item.resolved.as_class()?);
			if sup.isPresent() && !sup.get().get_qualified_name().equals("java.lang.Object") && self.type_mapper.is_jdk(&sup.get().get_qualified_name()) {
				item.fields.addFirst(BaseFieldInfo::new(&sup.get().get_qualified_name()));
			}
		}
	}

	/// /// D-MUT: a method that calls a `&mut self` method through `this` — an implied
	/// /// or explicit `this` receiver, or one of the class's own fields — must itself
	/// /// take `&mut self`. Each pass follows one call edge, so repeat until nothing
	/// /// changes; that also makes the result independent of declaration order and
	/// /// covers indirect mutation (see {@link RustCalls.selfCalls}).
	fn propagate_self_mut(&self) {
		let mut changed: bool = true;
		while changed {
			changed = false;
			for method in self.registry.all_methods() {
				if method.params().is_mut_self() {
					continue;
				}
				for call in method.calls().selfCalls {
					let callee: FunctionInfo = self.registry.method(call);
					if callee != null && callee.params().is_mut_self() {
						method.params().mutate_self();
						changed = true;
						break;
					}
				}
			}
		}
	}

	/// /// Finds the generated package a Java package path names, matching {@link RustPackage#id} exactly.
	/// /// The path has to be the module spelling a run writes its directories in (`nodeTypes`
	/// /// -> `node_types`, cf. {@link Java2Rust.packageId}): an id is built from the module names on
	/// /// disk, so the Java spelling never matches a camelCased package. The match stays exact because
	/// /// a shallow one roots a `use` line at a package the import does not name (cf.
	/// /// {@link RustImport}); the module a type was printed in sits below its package, which is
	/// /// what the use line's own type segments name.
	pub fn locate(&self, package_id: &java::lang::String) -> crate::java2rust::rust_package::RustPackage {
		for r#crate in self.crates {
			let pkg: RustPackage = r#crate.lib.locate(package_id);
			if pkg != null {
				return pkg;
			}
		}
		unimplemented!();
	}

	pub fn add_maven_dependency(&self, maven: &java::lang::String) /* thrown(java.lang.Exception) */ {
		let components: [String; _] = maven.split(":", 4);
		if components.length != 3 {
			return Err(Exception::new("Invalid maven dependency string '" + maven + "'"));
		}
		let path: [String; _] = components[0].split("\\.");
		let resolved: Path = Paths::get(&System::getProperty("user.home"), ".m2").resolve("repository", path).resolve(components[1], components[2]);
		let sources: Path = resolved.resolve(components[1] + "-" + components[2] + "-sources.jar");
		if Files::exists(sources) {
			self.add_source_zip(maven, components[1], &sources.toRealPath());
			return;
		}
		System::out.println("\tCould not locate sources jar");
		let jar: Path = resolved.resolve(components[1] + "-" + components[2] + ".jar");
		if !Files::exists(jar) {
			return Err(Exception::new(&"Could not locate '%s' at '%s'".formatted(maven, jar)));
		}
		System::out.println("\tRegistered jar");
		self.solvers.add(JarTypeSolver::new(&jar.toRealPath()));
	}

	pub fn add_source_zip(&self, id: &java::lang::String, name: &java::lang::String, path: &java::nio::file::Path) /* thrown(java.io.IOException | java.lang.RuntimeException) */ {
		// A unit inside the jar is addressed as <jar path>/<entry>; the log shortens it to
		// <jar file name>/<entry> (see {@link Diagnostics.sourceRoot}).
		self.diagnostics.source_root(path);
		let zip: SourceZip = SourceZip::new(path, self.parser_configuration);
		let solver: SourceZipTypeSolver = SourceZipTypeSolver::new(zip);
		self.solvers.add(solver);
		System::out.println("\tParsing sources jar...");
		solver.parse_if_necessary()?;
		for file in solver.paths {
			System::out.printf("\t%s\n", file);
		}
		System::out.printf("\tParsed %s source files%n", &solver.paths.size());
		System::out.printf("\tRegistered %s types%n", &solver.types.size());
		let jar: RustJar = RustJar::sources(id, name, zip, self.diagnostics, self.parser_configuration);
		self.add_jar(jar);
	}

	pub fn add_jar(&self, jar: &crate::java2rust::rust_jar::RustJar) {
		//TODO: ensure preliminary visits are made?
		self.crates.add(jar);
	}

	pub fn add_source_directory(&self, input: &java::io::File) {
		let src: File = input.toPath().resolve("src").toFile();
		let jar: RustJar = RustJar::new(&input.getAbsolutePath(), &FilenameUtils.remove_extension(&input.getName()), &src.toPath(), self.diagnostics, self.parser_configuration);
		if self.directories.contains(src) {
			return;
		}
		self.add_jar(jar);
		self.diagnostics.source_root(&input.toPath());
		if !self.add_item(src, jar, jar.lib) {
			return;
		}
		System::out.printf("\tParsed %s source files%n", &jar.units.size());
	}

	pub fn number_of_tasks_to_analyze(&self) -> i64 {
		return self.crates.size();
	}

	pub fn generate(&mut self, output: &java::nio::file::Path, analysis: &crate::java2rust::analysis_result::AnalysisResult) /* thrown(java.io.IOException | java.lang.IllegalStateException) */ {
		let files: Map = LinkedHashMap::new();
		for jar in self.crates {
			// D-PATH: a printed type path is rooted at `crate` only for its own crate.
			self.registry.printing = jar.name;
			for file in jar.output_plan().files().entrySet() {
				let destination: Path = Path::of(jar.name).resolve(&file.getKey()).normalize();
				if files.putIfAbsent(destination, &file.getValue()) != null {
					return Err(IllegalStateException::new("Output path collision: " + destination));
				}
			}
		}
		for file in files.entrySet() {
			let destination: Path = output.resolve(&file.getKey());
			Files::createDirectories(&destination.getParent());
			Files::writeString(destination, &file.getValue());
		}
		self.write_diagnostics(output);
	}

	pub fn generate(&mut self, output: &java::nio::file::Path) /* thrown(java.io.IOException | java.lang.IllegalStateException) */ {
		self.generate(output, AnalysisResult::new(&PreanalysisResult::snapshot(self.crates, &self.registry.all_items()), &List::copyOf(&self.registry.all_methods())))?;
	}

	/// /// Writes the collected diagnostics into `stderr.log`, beside the generated
	/// /// crates, so a run's errors can be reviewed after its stderr is gone.
	pub fn write_diagnostics(&self, output: &java::nio::file::Path) /* thrown(java.io.IOException) */ {
		Files::createDirectories(output);
		Files::writeString(&output.resolve(crate::java2rust::diagnostics::Diagnostics::LOG_FILE), &self.diagnostics.log());
	}

	pub fn describe(&self, expr: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression) -> java::lang::String {
		return self.describe(expr, false);
	}

	/// /// Describe an expression at a site that declares a slice (`&[T]`, the model's array type):
	/// /// the expression prints `&[…; N]`. {@link FieldInfo} and {@link StaticInfo} know their own
	/// /// declared type, so they pass that here; inside a body the sites set the flag themselves.
	pub fn describe(&self, expr: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, slice_site: bool) -> java::lang::String {
		if expr == null {
			return "";
		}
		let visitor: RustVisitor = RustVisitor::new(self);
		visitor.sliceSite = slice_site;
		expr.accept(visitor, null);
		return visitor.to_string();
	}

	pub fn describe(&self, stmt: &javaparser_core::com::github::javaparser::ast::stmt::statement::Statement, method: &crate::java2rust::function_info::FunctionInfo) -> java::lang::String {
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

	fn add_sub_item(&self, input: &java::io::File, jar: &crate::java2rust::rust_jar::RustJar, parent_module: &crate::java2rust::rust_package::RustPackage) -> bool {
		let module_name: String = FilenameUtils.remove_extension(&input.getName());
		let module: RustPackage = parent_module.submodule(module_name, crate::java2rust::rust_visibility::PUB);
		let added: bool = self.add_item(input, jar, module);
		if !added {
			module.delete();
		}
		return added;
	}

	fn add_item(&self, input: &java::io::File, jar: &crate::java2rust::rust_jar::RustJar, module: &crate::java2rust::rust_package::RustPackage) -> bool {
		let children: [File; _] = input.listFiles();
		if children == null {
			if input.getPath().endsWith(".java") {
				let r0 = 'try0: {
					jar.add(&input.toPath(), module);
					break 'try0 Ok(());
				};
				match r0 {
					Err(e) if java::lang::instance_of::<IOException>(e) => {
						self.diagnostics.error_every_time(&"Couldn't add unit to jar: %s".formatted(e));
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
			if self.add_sub_item(file, jar, module) {
				contains_source = true;
			}
		}
		if contains_source {
			self.directories.add(input);
		}
		return true;
	}
}