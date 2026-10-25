use crate::com::github::javaparser::ParserConfiguration;
use java::nio::file::Path;
use java::util::ArrayList;
use java::util::List;
use java::util::Map;
use java::util::Optional;
use java::util::concurrent::ConcurrentHashMap;

/// The structure of a Java project directory.
/// It was originally created specifically to quickly configure the symbol solver.
/// You can use it as a general container for project information.
/// <p>A project has a root directory, and it has zero or more directories that contain source code.
/// <p>To create a ProjectRoot use a CollectionStrategy, or instantiate ProjectRoot yourself.
pub struct ProjectRoot {
	root: /* Java */ java::nio::file::Path /**/,
	cache: HashMap</* Java */ java::nio::file::Path /**/, com::github::javaparser::utils::source_root::SourceRoot>,
	parser_configuration: com::github::javaparser::parser_configuration::ParserConfiguration,
}

impl ProjectRoot {
	pub fn new(root: &/* Java */ java::nio::file::Path /**/) -> com::github::javaparser::utils::project_root::ProjectRoot {
		this(root, ParserConfiguration::new());
	}

	pub fn new(root: &/* Java */ java::nio::file::Path /**/, parser_configuration: &com::github::javaparser::parser_configuration::ParserConfiguration) -> com::github::javaparser::utils::project_root::ProjectRoot {
		self.root = root;
		self.parserConfiguration = parser_configuration;
	}

	pub fn get_source_root(&self, source_root: &/* Java */ java::nio::file::Path /**/) -> /* Java */ java::util::Optional /**/ {
		return Optional::ofNullable(&self.cache.get(source_root));
	}

	pub fn get_source_roots(&self) -> Vec<com::github::javaparser::utils::source_root::SourceRoot> {
		return ArrayList::new(&self.cache.values());
	}

	pub fn add_source_root(&self, path: &/* Java */ java::nio::file::Path /**/) {
		self.cache.put(path, &SourceRoot::new(path).set_parser_configuration(self.parser_configuration));
	}

	pub fn get_root(&self) -> /* Java */ java::nio::file::Path /**/ {
		return self.root;
	}

	pub fn to_string(&self) -> String {
		return format!("ProjectRoot at {a0 = self.root} with {a1 = self.cache.values().toString()}");
	}
}