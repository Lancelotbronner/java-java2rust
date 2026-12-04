use crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::*;
use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use java::nio::file::FileVisitResult;
use crate::com::github::javaparser::java_parser::JavaParser;
use crate::com::github::javaparser::parse_problem_exception::ParseProblemException;
use crate::com::github::javaparser::parse_result::ParseResult;
use crate::com::github::javaparser::parser_configuration::ParserConfiguration;
use crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use crate::com::github::javaparser::printer::default_pretty_printer::DefaultPrettyPrinter;
use java::io::IOException;
use java::nio::charset::Charset;
use java::nio::file::FileVisitResult;
use java::nio::file::Files;
use java::nio::file::Path;
use java::nio::file::SimpleFileVisitor;
use java::nio::file::attribute::BasicFileAttributes;
use java::util::ArrayList;
use java::util::List;
use java::util::Map;
use java::util::concurrent::ConcurrentHashMap;
use java::util::concurrent::ForkJoinPool;
use java::util::concurrent::RecursiveAction;
use java::util::function::Function;
use java::util::regex::Pattern;
use java::util::stream::Collectors;

/// A collection of Java source files located in one directory and its subdirectories on the file system. The root directory
/// corresponds to the root of the package structure of the source files within. Files can be parsed and written back one
/// by one or all together. <b>Note that</b> the internal cache used is thread-safe.
/// <ul>
/// <li>methods called "tryToParse..." will return their result inside a "ParseResult", which supports parse successes and failures.</li>
/// <li>methods called "parse..." will return "CompilationUnit"s. If a file fails to parse, an exception is thrown.</li>
/// <li>methods ending in "...Parallelized" will speed up parsing by using multiple threads.</li>
/// </ul>
pub struct SourceRoot {
	root: java::nio::file::Path,
	cache: java::util::Map = ConcurrentHashMap::new(),
	parser_configuration: crate::com::github::javaparser::parser_configuration::ParserConfiguration = ParserConfiguration::new(),
	printer: java::util::function::Function = DefaultPrettyPrinter::new()::print,
}

impl SourceRoot {
	pub fn new(root: &java::nio::file::Path) /* thrown(java.lang.AssertionError | java.lang.IllegalArgumentException) */ -> crate::com::github::javaparser::utils::source_root::SourceRoot {
		let mut self_ = SourceRoot {
			root: null,
			..
		};

		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(root)?;
		if !Files::isDirectory(root) {
			return Err(IllegalArgumentException::new("Only directories are allowed as root path: " + root));
		}
		self_.root = root.normalize();
		Log::info("New source root at \"%s\"", || self_.root);
		self_
	}

	pub fn new(root: &java::nio::file::Path, parser_configuration: &crate::com::github::javaparser::parser_configuration::ParserConfiguration) -> crate::com::github::javaparser::utils::source_root::SourceRoot {
		let mut self_ = SourceRoot::new(root);

		self_.set_parser_configuration(parser_configuration);
		self_
	}

	/// Tries to parse a .java files under the source root and returns the ParseResult. It keeps track of the parsed file
	/// so you can write it out with the saveAll() call. Note that the cache grows with every file parsed, so if you
	/// don't need saveAll(), or you don't ask SourceRoot to parse files multiple times (where the cache is useful) you
	/// might want to use the parse method with a callback.
	/// @param startPackage files in this package and deeper are parsed. Pass "" to parse all files.
	pub fn try_to_parse(&self, start_package: &java::lang::String, filename: &java::lang::String, configuration: &crate::com::github::javaparser::parser_configuration::ParserConfiguration) -> crate::com::github::javaparser::parse_result::ParseResult {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(start_package)?;
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(filename)?;
		/* final */ let relative_path: Path = crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::file_in_package_relative_path(start_package, filename);
		if self.cache.containsKey(relative_path) {
			Log::trace("Retrieving cached %s", || relative_path);
			return self.cache.get(relative_path);
		}
		/* final */ let path: Path = self.root.resolve(relative_path);
		Log::trace("Parsing %s", || path);
		/* final */ let result: ParseResult<CompilationUnit> = JavaParser::new(configuration).parse(path)?;
		self.cache.put(relative_path, result);
		return result;
	}

	/// Tries to parse a .java files under the source root and returns the ParseResult. It keeps track of the parsed file
	/// so you can write it out with the saveAll() call. Note that the cache grows with every file parsed, so if you
	/// don't need saveAll(), or you don't ask SourceRoot to parse files multiple times (where the cache is useful) you
	/// might want to use the parse method with a callback.
	/// @param startPackage files in this package and deeper are parsed. Pass "" to parse all files.
	pub fn try_to_parse(&self, start_package: &java::lang::String, filename: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.try_to_parse(start_package, filename, self.parser_configuration)?;
	}

	/// Tries to parse all .java files in a package recursively, and returns all files ever parsed with this source root.
	/// It keeps track of all parsed files so you can write them out with a single saveAll() call. Note that the cache
	/// grows with every file parsed, so if you don't need saveAll(), or you don't ask SourceRoot to parse files multiple
	/// times (where the cache is useful) you might want to use the parse method with a callback.
	/// @param startPackage files in this package and deeper are parsed. Pass "" to parse all files.
	pub fn try_to_parse(&self, start_package: &java::lang::String) -> java::util::List {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(start_package)?;
		self.log_package(start_package);
		/* final */ let path: Path = crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::package_absolute_path(self.root, start_package);
		Files::walkFileTree(path, Anon::new());
		return self.get_cache();
	}

	fn is_sensible_directory_to_enter(&self, dir: &java::nio::file::Path) -> bool {
		/* final */ let dir_to_enter: String = dir.getFileName().toString();
		// Don't enter directories that cannot be packages.
		/* final */ let directory_is_a_valid_java_identifier: bool = crate::com::github::javaparser::utils::source_root::JAVA_IDENTIFIER.matcher(dir_to_enter).matches();
		// But we can enter in root directory even if the root directory is not considered as a valid java identifier
		if !self.root.equals(dir) && (Files::isHidden(dir) || !directory_is_a_valid_java_identifier) {
			Log::trace("Not processing directory \"%s\"", || dir_to_enter);
			return false;
		}
		return true;
	}

	/// Tries to parse all .java files under the source root recursively, and returns all files ever parsed with this
	/// source root. It keeps track of all parsed files so you can write them out with a single saveAll() call. Note that
	/// the cache grows with every file parsed, so if you don't need saveAll(), or you don't ask SourceRoot to parse
	/// files multiple times (where the cache is useful) you might want to use the parse method with a callback.
	pub fn try_to_parse(&self) -> java::util::List {
		return self.try_to_parse("")?;
	}

	/// Tries to parse all .java files in a package recursively using multiple threads, and returns all files ever parsed
	/// with this source root. A new thread is forked each time a new directory is visited and is responsible for parsing
	/// all .java files in that directory. <b>Note that</b> to ensure thread safety, a new parser instance is created for
	/// every file with the internal parser's (i.e. {@link #setParserConfiguration(ParserConfiguration)}) configuration.
	/// It keeps track of all parsed files so you can write them out with a single saveAll() call.
	/// Note that the cache grows with every file parsed,
	/// so if you don't need saveAll(), or you don't ask SourceRoot to parse files multiple times (where the cache is
	/// useful) you might want to use the parse method with a callback.
	/// @param startPackage files in this package and deeper are parsed. Pass "" to parse all files.
	pub fn try_to_parse_parallelized(&self, start_package: &java::lang::String) -> java::util::List {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(start_package)?;
		self.log_package(start_package);
		/* final */ let path: Path = crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::package_absolute_path(self.root, start_package);
		let parse: ParallelParse = ParallelParse::new(path, |file, attrs| {
			if !attrs.is_directory() && file.to_string().ends_with(".java") {
				let relative: Path = self.root.relativize(&file.get_parent());
				let r0 = 'try0: {
					match self.try_to_parse(&relative.toString(), &file.get_file_name().to_string(), self.parser_configuration) {
						Err(e) => break 'try0 Err(e),
						Ok(s) => s,
					};
					break 'try0 Ok(());
				};
				match r0 {
					Err(e) if java::lang::instance_of::<IOException>(e) => {
						Log::error(e);
					},
					Err(_) => (),
					Ok(_) => (),
				}
			}
			return Continue
		});
		let pool: ForkJoinPool = ForkJoinPool::new();
		pool.invoke(parse);
		return self.get_cache();
	}

	/// Tries to parse all .java files under the source root recursively using multiple threads, and returns all files
	/// ever parsed with this source root. A new thread is forked each time a new directory is visited and is responsible
	/// for parsing all .java files in that directory. <b>Note that</b> to ensure thread safety, a new parser instance is
	/// created for every file with the internal (i.e. {@link #setParserConfiguration(ParserConfiguration)}) configuration. It keeps track of
	/// all parsed files so you can write them out with a single saveAll() call. Note that the cache grows with every
	/// file parsed, so if you don't need saveAll(), or you don't ask SourceRoot to parse files multiple times (where the
	/// cache is useful) you might want to use the parse method with a callback.
	pub fn try_to_parse_parallelized(&self) -> java::util::List {
		return self.try_to_parse_parallelized("")?;
	}

	/// Parses a .java files under the source root and returns its CompilationUnit. It keeps track of the parsed file so
	/// you can write it out with the saveAll() call. Note that the cache grows with every file parsed, so if you don't
	/// need saveAll(), or you don't ask SourceRoot to parse files multiple times (where the cache is useful) you might
	/// want to use the parse method with a callback.
	/// @param startPackage files in this package and deeper are parsed. Pass "" to parse all files.
	/// @throws ParseProblemException when something went wrong.
	pub fn parse(&self, start_package: &java::lang::String, filename: &java::lang::String) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(start_package)?;
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(filename)?;
		let r0 = 'try0: {
			/* final */ let result: ParseResult<CompilationUnit> = match self.try_to_parse(start_package, filename) {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			};
			if result.is_successful() {
				return result.get_result().get();
			}
			break 'try0 Err(ParseProblemException::new(&result.get_problems()));
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<IOException>(e) => {
				return Err(ParseProblemException::new(e));
			},
			Err(_) => (),
			Ok(_) => (),
		}
	}

	fn callback(&self, absolute_path: &java::nio::file::Path, configuration: &crate::com::github::javaparser::parser_configuration::ParserConfiguration, callback: &crate::com::github::javaparser::utils::source_root::Callback) -> java::nio::file::FileVisitResult {
		let local_path: Path = self.root.relativize(absolute_path);
		Log::trace("Parsing %s", || local_path);
		let result: ParseResult<CompilationUnit> = JavaParser::new(configuration).parse(absolute_path)?;
		match callback.process(local_path, absolute_path, result) {
			Result::Save => result.get_result().ifPresent(|cu| self.save(cu, absolute_path)),
			Result::DontSave => Continue,
			Result::Terminate => Result::Terminate,
			_ => {
				return Err(AssertionError::new("Return an enum defined in SourceRoot.Callback.Result"));
			}
		}
	}

	/// Locates the .java file with the provided package and file name, parses it and passes it to the
	/// callback. In comparison to the other parse methods, this is much more memory efficient, but saveAll() won't work.
	/// @param startPackage The package containing the file
	/// @param filename The name of the file
	pub fn parse(&self, start_package: &java::lang::String, filename: &java::lang::String, configuration: &crate::com::github::javaparser::parser_configuration::ParserConfiguration, callback: &crate::com::github::javaparser::utils::source_root::Callback) -> crate::com::github::javaparser::utils::source_root::SourceRoot {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(start_package)?;
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(filename)?;
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(configuration)?;
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(callback)?;
		self.callback(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::file_in_package_absolute_path(self.root, start_package, filename), configuration, callback)?;
		return self;
	}

	/// Parses the provided .java file and passes it to the callback. In comparison to the other parse methods, this
	/// makes is much more memory efficient., but saveAll() won't work.
	pub fn parse(&self, start_package: &java::lang::String, filename: &java::lang::String, callback: &crate::com::github::javaparser::utils::source_root::Callback) -> crate::com::github::javaparser::utils::source_root::SourceRoot {
		self.parse(start_package, filename, self.parser_configuration, callback)?;
		return self;
	}

	/// Tries to parse all .java files in a package recursively and passes them one by one to the callback. In comparison
	/// to the other parse methods, this is much more memory efficient, but saveAll() won't work.
	/// @param startPackage files in this package and deeper are parsed. Pass "" to parse all files.
	pub fn parse(&self, start_package: &java::lang::String, configuration: &crate::com::github::javaparser::parser_configuration::ParserConfiguration, callback: &crate::com::github::javaparser::utils::source_root::Callback) -> crate::com::github::javaparser::utils::source_root::SourceRoot {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(start_package)?;
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(configuration)?;
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(callback)?;
		self.log_package(start_package);
		/* final */ let path: Path = crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::package_absolute_path(self.root, start_package);
		if Files::exists(path) {
			Files::walkFileTree(path, Anon_2::new());
		}
		return self;
	}

	pub fn parse(&self, start_package: &java::lang::String, callback: &crate::com::github::javaparser::utils::source_root::Callback) -> crate::com::github::javaparser::utils::source_root::SourceRoot {
		self.parse(start_package, self.parser_configuration, callback)?;
		return self;
	}

	fn log_package(&self, start_package: &java::lang::String) {
		if start_package.isEmpty() {
			return;
		}
		Log::info("Parsing package \"%s\"", || start_package);
	}

	/// Tries to parse all .java files in a package recursively using multiple threads, and passes them one by one to the
	/// callback. A new thread is forked each time a new directory is visited and is responsible for parsing all .java
	/// files in that directory. <b>Note that</b> the provided {@link Callback} code must be made thread-safe. <b>Note
	/// that</b> to ensure thread safety, a new parser instance is created for every file with the provided {@link
	/// ParserConfiguration}. In comparison to the other parse methods, this is much more memory efficient, but saveAll()
	/// won't work.
	/// @param startPackage files in this package and deeper are parsed. Pass "" to parse all files.
	pub fn parse_parallelized(&self, start_package: &java::lang::String, configuration: &crate::com::github::javaparser::parser_configuration::ParserConfiguration, callback: &crate::com::github::javaparser::utils::source_root::Callback) -> crate::com::github::javaparser::utils::source_root::SourceRoot {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(start_package)?;
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(configuration)?;
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(callback)?;
		self.log_package(start_package);
		/* final */ let path: Path = crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::package_absolute_path(self.root, start_package);
		if Files::exists(path) {
			let parse: ParallelParse = ParallelParse::new(path, |absolute_path, attrs| {
				if !attrs.is_directory() && absolute_path.to_string().ends_with(".java") {
					let r0 = 'try0: {
						return match self.callback(absolute_path, configuration, callback) {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
						break 'try0 Ok(());
					};
					match r0 {
						Err(e) if java::lang::instance_of::<IOException>(e) => {
							Log::error(e);
						},
						Err(_) => (),
						Ok(_) => {
							return match self.callback(absolute_path, configuration, callback) {
								Err(e) => break 'try0 Err(e),
								Ok(s) => s,
							};
						}
					}
				}
				return Continue
			});
			let pool: ForkJoinPool = ForkJoinPool::new();
			pool.invoke(parse);
		}
		return self;
	}

	/// Tries to parse all .java files in a package recursively using multiple threads, and passes them one by one to the
	/// callback. A new thread is forked each time a new directory is visited and is responsible for parsing all .java
	/// files in that directory. <b>Note that</b> the provided {@link Callback} code must be made thread-safe. <b>Note
	/// that</b> to ensure thread safety, a new parser instance is created for every file. In comparison to the other
	/// parse methods, this is much more memory efficient, but saveAll() won't work.
	/// @param startPackage files in this package and deeper are parsed. Pass "" to parse all files.
	pub fn parse_parallelized(&self, start_package: &java::lang::String, callback: &crate::com::github::javaparser::utils::source_root::Callback) -> crate::com::github::javaparser::utils::source_root::SourceRoot {
		return self.parse_parallelized(start_package, self.parserConfiguration, callback)?;
	}

	/// Tries to parse all .java files recursively using multiple threads, and passes them one by one to the callback. A
	/// new thread is forked each time a new directory is visited and is responsible for parsing all .java files in that
	/// directory. <b>Note that</b> the provided {@link Callback} code must be made thread-safe. <b>Note that</b> to
	/// ensure thread safety, a new parser instance is created for every file. In comparison to the other parse methods,
	/// this is much more memory efficient, but saveAll() won't work.
	pub fn parse_parallelized(&self, callback: &crate::com::github::javaparser::utils::source_root::Callback) -> crate::com::github::javaparser::utils::source_root::SourceRoot {
		return self.parse_parallelized("", self.parserConfiguration, callback)?;
	}

	/// Add a newly created Java file to the cache of this source root. It will be saved when saveAll is called.
	/// @param startPackage files in this package and deeper are parsed. Pass "" to parse all files.
	pub fn add(&self, start_package: &java::lang::String, filename: &java::lang::String, compilation_unit: &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit) -> crate::com::github::javaparser::utils::source_root::SourceRoot {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(start_package)?;
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(filename)?;
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(compilation_unit)?;
		Log::trace("Adding new file %s.%s", || start_package, || filename);
		/* final */ let path: Path = crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::file_in_package_relative_path(start_package, filename);
		/* final */ let parse_result: ParseResult<CompilationUnit> = ParseResult::new(compilation_unit, ArrayList::new(), null);
		self.cache.put(path, parse_result);
		return self;
	}

	/// Add a newly created Java file to the cache of this source root. It will be saved when saveAll is called. It needs
	/// to have its path set.
	pub fn add(&self, compilation_unit: &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit) -> crate::com::github::javaparser::utils::source_root::SourceRoot {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(compilation_unit)?;
		if compilation_unit.get_storage().isPresent() {
			/* final */ let path: Path = compilation_unit.get_storage().get().get_path();
			Log::trace("Adding new file %s", || path);
			/* final */ let parse_result: ParseResult<CompilationUnit> = ParseResult::new(compilation_unit, ArrayList::new(), null);
			self.cache.put(path, parse_result);
		} else {
			return Err(AssertionError::new("Files added with this method should have their path set."));
		}
		return self;
	}

	/// Save the given compilation unit to the given path.
	/// @param cu the compilation unit
	/// @param path the path of the java file
	fn save(&self, cu: &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit, path: &java::nio::file::Path) -> crate::com::github::javaparser::utils::source_root::SourceRoot {
		return self.save(cu, path, &self.parser_configuration.get_character_encoding());
	}

	/// Save the given compilation unit to the given path.
	/// @param cu the compilation unit
	/// @param path the path of the java file
	/// @param encoding  the encoding to use while saving the file
	fn save(&self, cu: &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit, path: &java::nio::file::Path, encoding: &java::nio::charset::Charset) -> crate::com::github::javaparser::utils::source_root::SourceRoot {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(cu)?;
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(path)?;
		cu.set_storage(path, encoding);
		cu.get_storage().get().save(self.printer)?;
		return self;
	}

	/// Saves all cached compilation units to the specified root directory.
	/// Path resolution follows java.nio.file.Path.resolve semantics:
	/// - Relative paths are resolved against the provided root.
	/// - Absolute paths remain unchanged (only normalized).
	/// @param root the destination root directory
	/// @param encoding the character encoding used when writing files
	/// @return this SourceRoot instance
	/// @throws NullPointerException if root is null
	pub fn save_all(&self, root: &java::nio::file::Path, encoding: &java::nio::charset::Charset) -> crate::com::github::javaparser::utils::source_root::SourceRoot {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(root)?;
		Log::info("Saving all files (%s) to %s", cache::size, || root);
		for e in self.cache.entrySet() {
			/* final */ let target: Path = self.resolve_path(root, &e.getKey())?;
			e.getValue().get_result().ifPresent(|cu| {
				Log::trace("Saving %s", || target);
				self.save(cu, target, encoding)?;
			});
		}
		return self;
	}

	/// Resolves and normalizes a cached path using java.nio.file.Path.resolve semantics.
	/// Rules:
	/// - If cachedPath is relative, it is resolved under newRoot.
	/// - If cachedPath is absolute, it is returned unchanged (only normalized).
	/// @param newRoot the root directory used for resolution
	/// @param cachedPath the original cached path (relative or absolute)
	/// @return the resolved and normalized target path
	/// @throws NullPointerException if either argument is null
	fn resolve_path(&self, new_root: &java::nio::file::Path, cached_path: &java::nio::file::Path) -> java::nio::file::Path {
		if new_root == null || cached_path == null {
			return Err(NullPointerException::new("newRoot/cachedPath must not be null"));
		}
		return if cached_path.isAbsolute() { cached_path.normalize() } else { new_root.resolve(cached_path).normalize() };
	}

	/// Save all previously parsed files back to a new path.
	/// @param root the root of the java packages
	pub fn save_all(&self, root: &java::nio::file::Path) -> crate::com::github::javaparser::utils::source_root::SourceRoot {
		return self.save_all(root, &self.parser_configuration.get_character_encoding())?;
	}

	/// Save all previously parsed files back to where they were found.
	pub fn save_all(&self) -> crate::com::github::javaparser::utils::source_root::SourceRoot {
		return self.save_all(self.root);
	}

	/// Save all previously parsed files back to where they were found, with the given encoding.
	/// @param encoding the encoding to use.
	pub fn save_all(&self, encoding: &java::nio::charset::Charset) -> crate::com::github::javaparser::utils::source_root::SourceRoot {
		return self.save_all(self.root, encoding)?;
	}

	/// The Java files that have been parsed by this source root object, or have been added manually.
	pub fn get_cache(&self) -> java::util::List {
		return ArrayList::new(&self.cache.values());
	}

	/// The CompilationUnits of the Java files that have been parsed succesfully by this source root object, or have been
	/// added manually.
	pub fn get_compilation_units(&self) -> java::util::List {
		return self.cache.values().stream().filter(ParseResult::isSuccessful).map(|p| p.get_result().get()).collect(&Collectors::toList());
	}

	/// The path that was passed in the constructor.
	pub fn get_root(&self) -> java::nio::file::Path {
		return self.root;
	}

	pub fn get_parser_configuration(&self) -> crate::com::github::javaparser::parser_configuration::ParserConfiguration {
		return self.parser_configuration;
	}

	/// Set the parser configuration that is used for parsing when no configuration is passed to a method.
	pub fn set_parser_configuration(&mut self, parser_configuration: &crate::com::github::javaparser::parser_configuration::ParserConfiguration) -> crate::com::github::javaparser::utils::source_root::SourceRoot {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(parser_configuration)?;
		self.parserConfiguration = parser_configuration;
		return self;
	}

	/// Set the printing function that transforms compilation units into a string to save.
	pub fn set_printer(&mut self, printer: &java::util::function::Function) -> crate::com::github::javaparser::utils::source_root::SourceRoot {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(printer)?;
		self.printer = printer;
		return self;
	}

	/// Get the printing function.
	pub fn get_printer(&self) -> java::util::function::Function {
		return self.printer;
	}

	pub fn to_string(&self) -> java::lang::String {
		return "SourceRoot at " + self.root;
	}
}

static JAVA_IDENTIFIER: java::util::regex::Pattern = Pattern::compile("\\p{javaJavaIdentifierStart}\\p{javaJavaIdentifierPart}*");

pub trait Callback {
	/// @param localPath the path to the file that was parsed, relative to the source root path.
	/// @param absolutePath the absolute path to the file that was parsed.
	/// @param result the result of parsing the file.
	fn process(&self, local_path: &java::nio::file::Path, absolute_path: &java::nio::file::Path, result: &crate::com::github::javaparser::parse_result::ParseResult) -> crate::com::github::javaparser::utils::source_root::Result;
}

enum Result {
	Save,
	DontSave,
	Terminate
}

struct Anon;

impl Anon {
	pub fn visit_file(&self, file: &java::nio::file::Path, attrs: &java::nio::file::attribute::BasicFileAttributes) -> java::nio::file::FileVisitResult {
		if !attrs.isDirectory() && file.toString().endsWith(".java") {
			let relative: Path = root.relativize(&file.getParent());
			self.try_to_parse(&relative.toString(), &file.getFileName().toString())?;
		}
		return Continue
	}

	pub fn pre_visit_directory(&self, dir: &java::nio::file::Path, attrs: &java::nio::file::attribute::BasicFileAttributes) -> java::nio::file::FileVisitResult {
		return if self.is_sensible_directory_to_enter(dir)? { Continue } else { SkipSubtree };
	}
}

struct Anon_2;

impl Anon_2 {
	pub fn visit_file(&self, absolute_path: &java::nio::file::Path, attrs: &java::nio::file::attribute::BasicFileAttributes) -> java::nio::file::FileVisitResult {
		if !attrs.isDirectory() && absolute_path.toString().endsWith(".java") {
			return self.callback(absolute_path, configuration, callback)?;
		}
		return Continue
	}

	pub fn pre_visit_directory(&self, dir: &java::nio::file::Path, attrs: &java::nio::file::attribute::BasicFileAttributes) -> java::nio::file::FileVisitResult {
		return if self.is_sensible_directory_to_enter(dir)? { Continue } else { SkipSubtree };
	}
}

/// Executes a recursive file tree walk using threads. A new thread is invoked for each new directory discovered
/// during the walk. For each file visited, the user-provided {@link VisitFileCallback} is called with the current
/// path and file attributes. Any shared resources accessed in a {@link VisitFileCallback} should be made
/// thread-safe.
struct ParallelParse {
	base: java::util::concurrent::RecursiveAction,
	root: crate::com::github::javaparser::utils::source_root::SourceRoot,
	callback: crate::com::github::javaparser::utils::source_root::VisitFileCallback,
}

impl ParallelParse {
	const serialVersionUID: i64 = 1;

	fn new(path: &java::nio::file::Path, callback: &crate::com::github::javaparser::utils::source_root::VisitFileCallback) -> crate::com::github::javaparser::utils::source_root::ParallelParse {
		let mut self_ = ParallelParse {
			base: java::util::concurrent::RecursiveAction::new(),
			root: null,
			callback: null,
		};

		self_.root = SourceRoot::new(path);
		self_.callback = callback;
		self_
	}

	fn compute(&self) {
		/* final */ let walks: List = ArrayList::new();
		let path: Path = self.root.get_root();
		let r0 = 'try0: {
			Files::walkFileTree(path, Anon_3::new());
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<IOException>(e) => {
				Log::error(e);
			},
			Err(_) => (),
			Ok(_) => (),
		}
		for w in walks {
			w.join();
		}
	}
}

impl java::util::concurrent::Future for ParallelParse {}

impl java::io::Serializable for ParallelParse {}

struct Anon_3;

impl Anon_3 {
	pub fn pre_visit_directory(&self, dir: &java::nio::file::Path, attrs: &java::nio::file::attribute::BasicFileAttributes) -> java::nio::file::FileVisitResult {
		if !root.is_sensible_directory_to_enter(dir)? {
			return SkipSubtree
		}
		if !dir.equals(path) {
			let w: ParallelParse = ParallelParse::new(dir, callback);
			w.fork();
			walks.add(w);
			return SkipSubtree
		}
		return Continue
	}

	pub fn visit_file(&self, file: &java::nio::file::Path, attrs: &java::nio::file::attribute::BasicFileAttributes) -> java::nio::file::FileVisitResult {
		return callback.process(file, attrs);
	}
}

trait VisitFileCallback {
	fn process(&self, file: &java::nio::file::Path, attrs: &java::nio::file::attribute::BasicFileAttributes) -> java::nio::file::FileVisitResult;
}