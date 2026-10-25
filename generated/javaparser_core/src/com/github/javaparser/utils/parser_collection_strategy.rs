use java::nio::file::FileVisitResult;
use crate::com::github::javaparser::ParserConfiguration;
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
	parser_configuration: com::github::javaparser::parser_configuration::ParserConfiguration,
}

impl ParserCollectionStrategy {
	pub fn new() -> com::github::javaparser::utils::parser_collection_strategy::ParserCollectionStrategy {
		this(ParserConfiguration::new());
	}

	pub fn new(parser_configuration: &com::github::javaparser::parser_configuration::ParserConfiguration) -> com::github::javaparser::utils::parser_collection_strategy::ParserCollectionStrategy {
		self.parserConfiguration = parser_configuration;
	}

	pub fn get_parser_configuration(&self) -> com::github::javaparser::parser_configuration::ParserConfiguration {
		return self.parser_configuration;
	}

	pub fn collect(&self, path: &/* Java */ java::nio::file::Path /**/) -> com::github::javaparser::utils::project_root::ProjectRoot {
		let project_root: ProjectRoot = ProjectRoot::new(path, self.parser_configuration);
		let r0 = 'try0: {
			Files::walkFileTree(path, Anon::new());
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ IOException) => {
				Log::error(e, "Unable to walk %s", || path);
			},
			Err(_) => (),
			Ok(_) => (),
		}
		return project_root;
	}
}

impl com::github::javaparser::utils::collection_strategy::CollectionStrategy for ParserCollectionStrategy {}

struct Anon;

impl Anon {
	pub fn visit_file(&self, file: &/* Java */ java::nio::file::Path /**/, attrs: &/* Java */ java::nio::file::attribute::BasicFileAttributes /**/) -> /* Java */ java::nio::file::FileVisitResult /**/ {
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

	pub fn pre_visit_directory(&self, dir: &/* Java */ java::nio::file::Path /**/, attrs: &/* Java */ java::nio::file::attribute::BasicFileAttributes /**/) -> /* Java */ java::nio::file::FileVisitResult /**/ {
		if Files::isHidden(dir) || (current_root != null && dir.startsWith(current_root)) {
			return SkipSubtree
		}
		return Continue
	}

	pub fn post_visit_directory(&self, dir: &/* Java */ java::nio::file::Path /**/, e: &/* Java */ java::io::IOException /**/) -> /* Java */ java::nio::file::FileVisitResult /**/ {
		if current_root != null && Files::isSameFile(dir, current_root) {
			project_root.add_source_root(dir);
			current_root = null;
		}
		return Continue
	}
}