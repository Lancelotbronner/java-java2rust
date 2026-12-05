use crate::com::github::javaparser::utils::*;
use java::lang::*;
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
	root: Path,
	cache: Map = ConcurrentHashMap::new(),
	parser_configuration: ParserConfiguration,
}

impl ProjectRoot {
	pub fn new(root: &Path) -> ProjectRoot {
		ProjectRoot::new(root, ParserConfiguration::new())
	}

	pub fn new(root: &Path, parser_configuration: &ParserConfiguration) -> ProjectRoot {
		let mut self_ = ProjectRoot {
			root: null,
			parser_configuration: null,
			..
		};

		self_.root = root;
		self_.parserConfiguration = parser_configuration;
		self_
	}

	pub fn get_source_root(&self, source_root: &Path) -> Optional {
		return Optional::ofNullable(&self.cache.get(source_root));
	}

	pub fn get_source_roots(&self) -> List {
		return ArrayList::new(&self.cache.values());
	}

	pub fn add_source_root(&self, path: &Path) {
		self.cache.put(path, &SourceRoot::new(path).set_parser_configuration(self.parser_configuration));
	}

	pub fn get_root(&self) -> Path {
		return self.root;
	}

	pub fn to_string(&self) -> String {
		return "ProjectRoot at " + self.root + " with " + self.cache.values().toString();
	}
}