use javaparser_core::com::github::javaparser::parse_start::ParseStart::COMPILATION_UNIT;
use javaparser_core::com::github::javaparser::parser_configuration::LanguageLevel::BLEEDING_EDGE;
use javaparser_core::com::github::javaparser::providers::Providers::provider;
use javaparser_core::com::github::javaparser::java_parser::JavaParser;
use javaparser_core::com::github::javaparser::parser_configuration::ParserConfiguration;
use javaparser_core::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use javaparser_core::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration;
use javaparser_core::com::github::javaparser::ast::modules::module_directive::ModuleDirective;
use javaparser_core::com::github::javaparser::resolution::navigator::Navigator;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::cache::cache::Cache;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use crate::com::github::javaparser::symbolsolver::cache::guava_cache::GuavaCache;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::utils::file_utils::FileUtils;
// use com::google::common::cache::CacheBuilder;  // no such package in this run
use java::io::File;
use java::io::IOException;
use java::nio::file::DirectoryStream;
use java::nio::file::Files;
use java::nio::file::Path;
use java::nio::file::Paths;
use java::util;
use java::util::stream::Collectors;
use java::util::stream::Stream;

/// Defines a directory containing source code that should be used for solving symbols.
/// The directory must correspond to the root package of the files within.
/// @author Federico Tomassetti
pub struct JavaParserTypeSolver {
	src_dir: java::nio::file::Path,
	java_parser: javaparser_core::com::github::javaparser::java_parser::JavaParser,
	parent: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	parsed_files: javaparser_core::com::github::javaparser::resolution::cache::cache::Cache,
	parsed_directories: javaparser_core::com::github::javaparser::resolution::cache::cache::Cache,
	found_types: javaparser_core::com::github::javaparser::resolution::cache::cache::Cache,
	modules_to_exported_packages: java::util::HashMap,
}

impl JavaParserTypeSolver {
	const CACHE_SIZE_UNSET: i32 = -1;

	pub fn new(src_dir: &java::io::File) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::java_parser_type_solver::JavaParserTypeSolver {
		let mut self_ = JavaParserTypeSolver::new(&src_dir.toPath());
		self_
	}

	pub fn new(src_dir: &java::lang::String) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::java_parser_type_solver::JavaParserTypeSolver {
		let mut self_ = JavaParserTypeSolver::new(File::new(src_dir));
		self_
	}

	pub fn new(src_dir: &java::nio::file::Path) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::java_parser_type_solver::JavaParserTypeSolver {
		let mut self_ = JavaParserTypeSolver::new(src_dir, &ParserConfiguration::new().set_language_level(javaparser_core::com::github::javaparser::parser_configuration::BLEEDING_EDGE));
		self_
	}

	pub fn new(src_dir: &java::io::File, parser_configuration: &javaparser_core::com::github::javaparser::parser_configuration::ParserConfiguration) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::java_parser_type_solver::JavaParserTypeSolver {
		let mut self_ = JavaParserTypeSolver::new(&src_dir.toPath(), parser_configuration);
		self_
	}

	pub fn new(src_dir: &java::lang::String, parser_configuration: &javaparser_core::com::github::javaparser::parser_configuration::ParserConfiguration) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::java_parser_type_solver::JavaParserTypeSolver {
		let mut self_ = JavaParserTypeSolver::new(File::new(src_dir), parser_configuration);
		self_
	}

	pub fn new(src_dir: &java::nio::file::Path, parser_configuration: &javaparser_core::com::github::javaparser::parser_configuration::ParserConfiguration) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::java_parser_type_solver::JavaParserTypeSolver {
		let mut self_ = JavaParserTypeSolver::new(src_dir, parser_configuration, crate::com::github::javaparser::symbolsolver::resolution::typesolvers::java_parser_type_solver::JavaParserTypeSolver::CACHE_SIZE_UNSET);
		self_
	}

	fn build_cache<TKey, TValue>(&self, cache_size_limit: i64) -> javaparser_core::com::github::javaparser::resolution::cache::cache::Cache {
		let cache_builder: CacheBuilder<Object, Object> = CacheBuilder.new_builder().soft_values();
		if cache_size_limit != crate::com::github::javaparser::symbolsolver::resolution::typesolvers::java_parser_type_solver::JavaParserTypeSolver::CACHE_SIZE_UNSET {
			cache_builder.maximum_size(cache_size_limit);
		}
		return GuavaCache::new(&cache_builder.build());
	}

	pub fn new(src_dir: &java::nio::file::Path, parser_configuration: &javaparser_core::com::github::javaparser::parser_configuration::ParserConfiguration, cache_size_limit: i64) /* thrown(java.lang.IllegalStateException | java.lang.RuntimeException) */ -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::java_parser_type_solver::JavaParserTypeSolver {
		let mut self_ = JavaParserTypeSolver {
			src_dir: null,
			java_parser: null,
			parent: null,
			parsed_files: null,
			parsed_directories: null,
			found_types: null,
			modules_to_exported_packages: null,
		};

		if !Files::exists(src_dir) || !Files::isDirectory(src_dir) {
			return Err(IllegalStateException::new("SrcDir does not exist or is not a directory: " + src_dir));
		}
		self_.srcDir = src_dir;
		self_.java_parser = JavaParser::new(parser_configuration);
		self_.parsed_files = self_.build_cache(cache_size_limit);
		self_.parsed_directories = self_.build_cache(cache_size_limit);
		self_.found_types = self_.build_cache(cache_size_limit);
		self_.modules_to_exported_packages = HashMap::new();
		self_.populate_module_info_cache(src_dir)?;
		self_
	}

	fn populate_module_info_cache(&self, src_dir: &java::nio::file::Path) /* thrown(java.lang.IllegalStateException | java.lang.RuntimeException) */ {
		let r0 = 'try0: {
			{ let files: Stream = Files::walk(src_dir); let modules: List = files.filter(|path| path.endsWith("module-info.java")).map(self::parse).filter(|cu| cu.isPresent() && cu.get().get_module().isPresent()).map(|cu| cu.get().get_module().get()).collect(&Collectors::toList());
			for module in modules {
				let exported_packages: ArrayList = ArrayList::new();
				for directive in module.get_directives() {
					if directive.is_module_exports_directive() {
						exported_packages.add(&match directive.as_module_exports_directive() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						}.get_name_as_string());
					}
				}
				self.modules_to_exported_packages.put(&module.get_name_as_string(), exported_packages);
			} }
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<IOException>(e) => {
				break 'try0 Err(RuntimeException::new(e));
			},
			Err(_) => (),
			Ok(_) => (),
		}
	}

	pub fn new(src_dir: &java::nio::file::Path, java_parser: &javaparser_core::com::github::javaparser::java_parser::JavaParser, parsed_files_cache: &javaparser_core::com::github::javaparser::resolution::cache::cache::Cache, parsed_directories_cache: &javaparser_core::com::github::javaparser::resolution::cache::cache::Cache, found_types_cache: &javaparser_core::com::github::javaparser::resolution::cache::cache::Cache) /* thrown(java.lang.IllegalStateException | java.lang.RuntimeException) */ -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::java_parser_type_solver::JavaParserTypeSolver {
		let mut self_ = JavaParserTypeSolver {
			src_dir: null,
			java_parser: null,
			parent: null,
			parsed_files: null,
			parsed_directories: null,
			found_types: null,
			modules_to_exported_packages: null,
		};

		Objects::requireNonNull(src_dir, "The srcDir can't be null.");
		Objects::requireNonNull(java_parser, "The javaParser can't be null.");
		Objects::requireNonNull(parsed_files_cache, "The parsedFilesCache can't be null.");
		Objects::requireNonNull(parsed_directories_cache, "The parsedDirectoriesCache can't be null.");
		Objects::requireNonNull(found_types_cache, "The foundTypesCache can't be null.");
		if !Files::exists(src_dir) || !Files::isDirectory(src_dir) {
			return Err(IllegalStateException::new("SrcDir does not exist or is not a directory: " + src_dir));
		}
		self_.srcDir = src_dir;
		self_.javaParser = java_parser;
		self_.parsedFiles = parsed_files_cache;
		self_.parsedDirectories = parsed_directories_cache;
		self_.foundTypes = found_types_cache;
		self_.modules_to_exported_packages = HashMap::new();
		self_.populate_module_info_cache(src_dir)?;
		self_
	}

	pub fn to_string(&self) -> java::lang::String {
		return "JavaParserTypeSolver{" + "srcDir=" + self.src_dir + ", parent=" + self.parent + '}';
	}

	pub fn get_parent(&self) -> javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver {
		return self.parent;
	}

	pub fn set_parent(&mut self, parent: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) /* thrown(java.lang.IllegalStateException) */ {
		Objects::requireNonNull(parent);
		if self.parent != null {
			return Err(IllegalStateException::new("This TypeSolver already has a parent."));
		}
		if parent == self {
			return Err(IllegalStateException::new("The parent of this TypeSolver cannot be itself."));
		}
		self.parent = parent;
	}

	fn parse(&mut self, src_file: &java::nio::file::Path) -> java::util::Optional {
		let r0 = 'try0: {
			let cached_parsed_file: Optional = self.parsed_files.get(&src_file.toAbsolutePath());
			// If the value is already cached
			if cached_parsed_file.isPresent() {
				return cached_parsed_file.get();
			}
			// Otherwise load it
			if !Files::exists(src_file) || !Files::isRegularFile(src_file) {
				self.parsed_files.put(&src_file.toAbsolutePath(), &Optional::empty());
				return Optional::empty();
			}
			// JavaParser only allow one parse at time.
			synchronized (self.java_parser) {
				let compilation_unit: Optional = match self.java_parser.parse(COMPILATION_UNIT, &match javaparser_core::com::github::javaparser::providers::Providers::provider(src_file, &self.java_parser.get_parser_configuration().get_character_encoding()) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				}) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				}.get_result().map(|cu| cu.set_storage(src_file));
				self.parsed_files.put(&src_file.toAbsolutePath(), compilation_unit);
				return compilation_unit;
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<IOException>(e) => {
				break 'try0 Err(RuntimeException::new("Issue while parsing while type solving: " + src_file.toAbsolutePath(), e));
			},
			Err(_) => (),
			Ok(_) => (),
		}
	}

	/// Note that this parse only files directly contained in this directory.
	/// It does not traverse recursively all children directory.
	fn parse_directory(&mut self, src_directory: &java::nio::file::Path) -> java::util::List {
		return self.parse_directory(src_directory, false)?;
	}

	fn parse_directory_recursively(&mut self, src_directory: &java::nio::file::Path) -> java::util::List {
		return self.parse_directory(src_directory, true)?;
	}

	fn parse_directory(&mut self, src_directory: &java::nio::file::Path, recursively: bool) -> java::util::List {
		let r0 = 'try0: {
			let cached_value: Optional = self.parsed_directories.get(&src_directory.toAbsolutePath());
			if cached_value.isPresent() {
				return cached_value.get();
			}
			// If not cached, we need to load it
			let units: List = ArrayList::new();
			if Files::exists(src_directory) {
				let r1 = 'try1: {
					{ let srcDirectoryStream: DirectoryStream = Files::newDirectoryStream(src_directory); src_directory_stream.forEach(|file| {
						if file.getFileName().toString().toLowerCase().endsWith(".java") {
							match self.parse(file) {
								Err(e) => break 'try1 Err(e),
								Ok(s) => s,
							}.ifPresent(units::add);
						} else if recursively && file.toFile().isDirectory() {
							units.addAll(&match self.parse_directory_recursively(file) {
								Err(e) => break 'try1 Err(e),
								Ok(s) => s,
							});
						}
					}); }
					break 'try1 Ok(());
				};
				match r1 {
					Err(_) => (),
					Ok(_) => (),
				}
			}
			self.parsed_directories.put(&src_directory.toAbsolutePath(), units);
			return units;
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<IOException>(e) => {
				break 'try1 Err(RuntimeException::new("Unable to parse directory due to an exception. Directory:" + src_directory.toAbsolutePath(), e));
			},
			Err(_) => (),
			Ok(_) => {
				return units;
			}
		}
	}

	pub fn try_to_solve_type(&mut self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let cached_value: Optional = self.found_types.get(name);
		if cached_value.isPresent() {
			return cached_value.get();
		}
		// Otherwise load it
		let result: SymbolReference<ResolvedReferenceTypeDeclaration> = self.try_to_solve_type_uncached(name);
		self.found_types.put(name, result);
		return result;
	}

	fn try_to_solve_type_uncached(&mut self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let name_elements: [String; _] = name.split("\\.");
		for i in ((0 + 1)..(nameElements.length + 1)).rev() {
			let file_path: StringBuilder = StringBuilder::new(&self.src_dir.toAbsolutePath().toString());
			for j in 0..i {
				file_path.append(File::separator).append(name_elements[j]);
			}
			file_path.append(".java");
			let type_name: StringBuilder = StringBuilder::new();
			for j in i - 1..name_elements.length {
				if j != i - 1 {
					type_name.append(".");
				}
				type_name.append(name_elements[j]);
			}
			let mut dir_to_parse: String = null;
			// As an optimization we first try to look in the canonical position where we expect to find the file
			if FileUtils::is_valid_path(&file_path.toString()) {
				let src_file: Path = Paths::get(&file_path.toString());
				let compilation_unit: Optional = self.parse(src_file)?;
				if compilation_unit.isPresent() {
					let ast_type_declaration: Optional = Navigator::find_type(&compilation_unit.get(), &type_name.toString());
					if ast_type_declaration.isPresent() {
						return SymbolReference::solved(&JavaParserFacade::get(self).get_type_declaration(&ast_type_declaration.get()));
					}
				}
				dir_to_parse = src_file.getParent().normalize().toString();
			} else {
				dir_to_parse = FileUtils::get_parent_path(&file_path.toString());
			}
			// We try just in the same package, for classes defined in a file not named as the class itself
			if FileUtils::is_valid_path(dir_to_parse) {
				let compilation_units: List = self.parse_directory(&Paths::get(dir_to_parse))?;
				for compilation_unit in compilation_units {
					let ast_type_declaration: Optional = Navigator::find_type(compilation_unit, &type_name.toString());
					if ast_type_declaration.isPresent() {
						return SymbolReference::solved(&JavaParserFacade::get(self).get_type_declaration(&ast_type_declaration.get()));
					}
				}
			}
		}
		return SymbolReference::unsolved();
	}

	pub fn try_to_solve_type_in_module(&mut self, qualified_module_name: &java::lang::String, simple_type_name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		if self.modules_to_exported_packages.containsKey(qualified_module_name) {
			for package_candidate in self.modules_to_exported_packages.get(qualified_module_name) {
				let maybe_type: SymbolReference<ResolvedReferenceTypeDeclaration> = self.try_to_solve_type(package_candidate + "." + simple_type_name);
				if maybe_type.is_solved() {
					return maybe_type;
				}
			}
		}
		return SymbolReference::unsolved();
	}
}

impl crate::com::github::javaparser::resolution::type_solver::TypeSolver for JavaParserTypeSolver {}