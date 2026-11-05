use java::nio::file::FileVisitResult;
use crate::com::github::javaparser::parser_configuration::ParserConfiguration;
use java::io::IOException;
use java::nio::file;
use java::nio::file::attribute::BasicFileAttributes;

/// A brute force {@link CollectionStrategy} for discovering a project structure.
/// It will search through the given project root path for Java files,
/// look at their package declarations, and figure out the root directories for those files.
/// No project definition files like pom.xml or build.gradle are used.
/// This strategy is crude, but can work for many cases.
/// Note that any build artifacts will also be detected: jar files in target directories and so on.
/// Note that if your project has a module-info.java file, ensure that you have set the language level to at least 9.
pub struct ParserCollectionStrategy {
	parser_configuration: crate::com::github::javaparser::parser_configuration::ParserConfiguration,
}

impl ParserCollectionStrategy {
	pub fn new() -> crate::com::github::javaparser::utils::parser_collection_strategy::ParserCollectionStrategy {
		let mut self_ = ParserCollectionStrategy::new(ParserConfiguration::new());
		self_
	}

	pub fn new(parser_configuration: &crate::com::github::javaparser::parser_configuration::ParserConfiguration) -> crate::com::github::javaparser::utils::parser_collection_strategy::ParserCollectionStrategy {
		let mut self_ = ParserCollectionStrategy {
			parser_configuration: null,
		};

		self_.parserConfiguration = parser_configuration;
		self_
	}

	pub fn get_parser_configuration(&self) -> crate::com::github::javaparser::parser_configuration::ParserConfiguration {
		return self.parser_configuration;
	}

	pub fn collect(&self, path: &java::nio::file::Path) -> crate::com::github::javaparser::utils::project_root::ProjectRoot {
		let project_root: ProjectRoot = ProjectRoot::new(path, self.parser_configuration);
		let r0 = 'try0: {
			Files::walkFileTree(path, Anon::new());
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<IOException>(e) => {
				Log::error(e, "Unable to walk %s", || path);
			},
			Err(_) => (),
			Ok(_) => (),
		}
		return project_root;
	}
}

impl crate::com::github::javaparser::utils::collection_strategy::CollectionStrategy for ParserCollectionStrategy {}

struct Anon;

impl Anon {
	pub fn visit_file(&self, file: &java::nio::file::Path, attrs: &java::nio::file::attribute::BasicFileAttributes) -> java::nio::file::FileVisitResult {
		if "module-info.java".equals(&file.getFileName().toString()) {
			// directory.
			return Continue
		}
		if java_matcher.matches(file) {
			current_root = self.get_root(file)?.orElse(null);
			if current_root != null {
				return SkipSiblings
			}
		}
		return Continue
	}

	pub fn pre_visit_directory(&self, dir: &java::nio::file::Path, attrs: &java::nio::file::attribute::BasicFileAttributes) -> java::nio::file::FileVisitResult {
		if Files::isHidden(dir) || (current_root != null && dir.startsWith(current_root)) {
			return SkipSubtree
		}
		return Continue
	}

	pub fn post_visit_directory(&self, dir: &java::nio::file::Path, e: &java::io::IOException) -> java::nio::file::FileVisitResult {
		if current_root != null && Files::isSameFile(dir, current_root) {
			project_root.add_source_root(dir);
			current_root = null;
		}
		return Continue
	}
}