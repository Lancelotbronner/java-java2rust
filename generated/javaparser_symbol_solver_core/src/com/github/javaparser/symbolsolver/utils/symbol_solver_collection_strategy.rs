use java::nio::file::FileVisitResult::CONTINUE;
use java::nio::file::FileVisitResult::SKIP_SUBTREE;
use javaparser_core::com::github::javaparser::parser_configuration::ParserConfiguration;
use crate::com::github::javaparser::symbolsolver::java_symbol_solver::JavaSymbolSolver;
use crate::com::github::javaparser::symbolsolver::resolution::typesolvers::combined_type_solver::CombinedTypeSolver;
use crate::com::github::javaparser::symbolsolver::resolution::typesolvers::jar_type_solver::JarTypeSolver;
use crate::com::github::javaparser::symbolsolver::resolution::typesolvers::java_parser_type_solver::JavaParserTypeSolver;
use crate::com::github::javaparser::symbolsolver::resolution::typesolvers::reflection_type_solver::ReflectionTypeSolver;
use javaparser_core::com::github::javaparser::utils::collection_strategy::CollectionStrategy;
use javaparser_core::com::github::javaparser::utils::log::Log;
use javaparser_core::com::github::javaparser::utils::project_root::ProjectRoot;
use java::io::IOException;
use java::nio::file;
use java::nio::file::attribute::BasicFileAttributes;

/// {@link CollectionStrategy} which collects all SourceRoots and initialises the TypeSolver and
/// returns the SourceRoots configured with the TypeSolver in a ProjectRoot object.
pub struct SymbolSolverCollectionStrategy {
	parser_configuration: javaparser_core::com::github::javaparser::parser_configuration::ParserConfiguration,
	type_solver: crate::com::github::javaparser::symbolsolver::resolution::typesolvers::combined_type_solver::CombinedTypeSolver = CombinedTypeSolver::new(ReflectionTypeSolver::new(false)),
}

impl SymbolSolverCollectionStrategy {
	pub fn new() -> crate::com::github::javaparser::symbolsolver::utils::symbol_solver_collection_strategy::SymbolSolverCollectionStrategy {
		let mut self_ = SymbolSolverCollectionStrategy::new(ParserConfiguration::new());
		self_
	}

	pub fn new(parser_configuration: &javaparser_core::com::github::javaparser::parser_configuration::ParserConfiguration) -> crate::com::github::javaparser::symbolsolver::utils::symbol_solver_collection_strategy::SymbolSolverCollectionStrategy {
		let mut self_ = SymbolSolverCollectionStrategy {
			parser_configuration: null,
			..
		};

		// Allow the symbol resolver to be set via the given parser configuration
		self_.parserConfiguration = parser_configuration;
		if !parser_configuration.get_symbol_resolver().isPresent() {
			self_.parserConfiguration.set_symbol_resolver(JavaSymbolSolver::new(self_.type_solver));
		}
		self_
	}

	pub fn get_parser_configuration(&self) -> javaparser_core::com::github::javaparser::parser_configuration::ParserConfiguration {
		return self.parser_configuration;
	}

	pub fn collect(&self, path: &java::nio::file::Path) -> javaparser_core::com::github::javaparser::utils::project_root::ProjectRoot {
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

impl crate::com::github::javaparser::utils::collection_strategy::CollectionStrategy for SymbolSolverCollectionStrategy {}

struct Anon;

impl Anon {
	pub fn visit_file(&self, file: &java::nio::file::Path, attrs: &java::nio::file::attribute::BasicFileAttributes) -> java::nio::file::FileVisitResult {
		if java_matcher.matches(file) {
			let parent: String = file.getParent().toString();
			// source directory is logging-log4j1\src\main\java)
			if !parent.equals(previous_source_directory) {
				Log::info("Trying to compute the source root from %s", || file.toString());
				previous_source_directory = parent;
				current_project_dir = self.get_root(file)?.orElse(null);
			}
			if current_root == null || (current_project_dir != null && !current_project_dir.equals(current_root)) {
				current_root = current_project_dir;
				if current_root != null {
					Log::info("New current source root is %s", || current_root.toString());
				}
			}
		} else if jar_matcher.matches(file) {
			Log::info("Jar file is found %s", || file.toString());
			type_solver.add(JarTypeSolver::new(&file.toString()));
		}
		return Continue
	}

	pub fn pre_visit_directory(&self, dir: &java::nio::file::Path, attrs: &java::nio::file::attribute::BasicFileAttributes) -> java::nio::file::FileVisitResult {
		if Files::isHidden(dir) {
			Log::info("Skipping sub-tree %s", || dir.toString());
			return SkipSubtree
		}
		return Continue
	}

	pub fn post_visit_directory(&self, dir: &java::nio::file::Path, e: &java::io::IOException) -> java::nio::file::FileVisitResult {
		if current_root != null && Files::isSameFile(dir, current_root) {
			Log::info("Adding source root %s", || dir.toString());
			project_root.add_source_root(dir);
			type_solver.add(JavaParserTypeSolver::new(&current_root.toFile(), parser_configuration));
			current_root = null;
		}
		return Continue
	}
}