use crate::com::github::javaparser::java_parser::JavaParser;
use crate::com::github::javaparser::parse_problem_exception::ParseProblemException;
use crate::com::github::javaparser::parse_result::ParseResult;
use crate::com::github::javaparser::parser_configuration::ParserConfiguration;
use crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use java::io::IOException;
use java::nio::file::FileSystems;
use java::nio::file::Path;
use java::nio::file::PathMatcher;
use java::util::Optional;

/// A strategy for discovering the structure of a project.
/// Implementations could read a pom.xml, a Gradle build file, a makefile...
pub trait CollectionStrategy {
	fn get_parser_configuration(&self) -> crate::com::github::javaparser::parser_configuration::ParserConfiguration;

	fn collect(&self, path: &java::nio::file::Path) -> crate::com::github::javaparser::utils::project_root::ProjectRoot;

	fn get_root(&self, file: &java::nio::file::Path) -> java::util::Optional {
		let r0 = 'try0: {
			/* final */ let java_parser: JavaParser = JavaParser::new(&self.get_parser_configuration());
			/* final */ let parse_result: ParseResult<CompilationUnit> = match java_parser.parse(file) {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			};
			if parse_result.is_successful() {
				if parse_result.get_result().isPresent() {
					/* final */ let storage: Optional = parse_result.get_result().flatMap(CompilationUnit::getStorage);
					if storage.isPresent() {
						if "module-info.java".equals(&storage.get().get_file_name()) {
							// directory.
							return Optional::empty();
						}
						return storage.map(Storage::getSourceRoot);
					}
					Log::info("Storage information not present -- an issue with providing a string rather than file reference?");
				}
				Log::info("Parse result not present");
			}
			Log::info("Parsing was not successful.");
			Log::info("There were (%d) problems parsing file: %s", || parse_result.get_problems().size(), parseResult::getProblems);
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<ParseProblemException>(e) => {
				Log::info("Problem parsing file %s : %s", || file, || e.getLocalizedMessage());
			},
			Err(e) if java::lang::instance_of::<RuntimeException>(e) => {
				Log::info("Could not parse file %s : %s", || file, || e.getLocalizedMessage());
			},
			Err(e) if java::lang::instance_of::<IOException>(e) => {
				Log::info("Could not read file %s : %s", || file, || e.getLocalizedMessage());
			},
			Err(_) => (),
			Ok(_) => (),
		}
		return Optional::empty();
	}

	fn get_path_matcher(&self, pattern: &java::lang::String) -> java::nio::file::PathMatcher {
		return FileSystems::getDefault().getPathMatcher(pattern);
	}
}