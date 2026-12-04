use crate::com::github::javaparser::parser_configuration::ParserConfiguration;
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
	root: java::nio::file::Path,
	cache: java::util::Map = ConcurrentHashMap::new(),
	parser_configuration: crate::com::github::javaparser::parser_configuration::ParserConfiguration,
}

impl ProjectRoot {
	pub fn new(root: &java::nio::file::Path) -> crate::com::github::javaparser::utils::project_root::ProjectRoot {
		let mut self_ = ProjectRoot::new(root, ParserConfiguration::new());
		self_
	}

	pub fn new(root: &java::nio::file::Path, parser_configuration: &crate::com::github::javaparser::parser_configuration::ParserConfiguration) -> crate::com::github::javaparser::utils::project_root::ProjectRoot {
		let mut self_ = ProjectRoot {
			root: null,
			parser_configuration: null,
			..
		};

		self_.root = root;
		self_.parserConfiguration = parser_configuration;
		self_
	}

	pub fn get_source_root(&self, source_root: &java::nio::file::Path) -> java::util::Optional {
		return Optional::ofNullable(&self.cache.get(source_root));
	}

	pub fn get_source_roots(&self) -> java::util::List {
		return ArrayList::new(&self.cache.values());
	}

	pub fn add_source_root(&self, path: &java::nio::file::Path) {
		self.cache.put(path, &SourceRoot::new(path).set_parser_configuration(self.parser_configuration));
	}

	pub fn get_root(&self) -> java::nio::file::Path {
		return self.root;
	}

	pub fn to_string(&self) -> java::lang::String {
		return "ProjectRoot at " + self.root + " with " + self.cache.values().toString();
	}
}