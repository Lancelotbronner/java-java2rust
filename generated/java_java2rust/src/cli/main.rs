use javaparser_core::com::github::javaparser::parse_result::ParseResult;
use javaparser_core::com::github::javaparser::parser_configuration::ParserConfiguration;
use javaparser_core::com::github::javaparser::problem::Problem;
use javaparser_core::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use crate::java2rust::java_transpiler::JavaTranspiler;
use crate::java2rust::rust_jar::RustJar;
use picocli::picocli::command_line::CommandLine;
use picocli::picocli::command_line::Option;
use picocli::picocli::command_line::Parameters;
use java::io::File;
use java::io::IOException;
use java::nio::file::Paths;
use java::util::Arrays;

pub struct Main {
	language_level: javaparser_core::com::github::javaparser::parser_configuration::LanguageLevel = javaparser_core::com::github::javaparser::parser_configuration::LanguageLevel::Java25,
}

impl Main {
	pub fn main(args: &[java::lang::String]) {
		let exit_code: i32 = CommandLine::new(Main::new()).execute(args);
		System::exit(exit_code);
	}

	fn transpile(&self, output: &java::io::File, sources: &[java::io::File], maven: &[java::lang::String]) /* thrown(java.io.IOException | java.lang.Exception | java.lang.IllegalArgumentException | java.lang.IllegalStateException | picocli.CommandLine.ParameterException) */ {
		if output == null {
			return Err(ParameterException::new(CommandLine::new(self), "Missing required parameter: <output>"));
		}
		let transpiler: JavaTranspiler = JavaTranspiler::new(self.language_level);
		let source_files: [File; _] = if sources == null { [None; 0] } else { sources };
		let dependencies: [String; _] = if maven == null { [None; 0] } else { maven };
		for i in 0..source_files.length {
			let r0 = 'try0: {
				source_files[i] = source_files[i].getCanonicalFile();
				break 'try0 Ok(());
			};
			match r0 {
				Err(e) if java::lang::instance_of::<IOException>(e) => {
					transpiler.diagnostics.error_every_time(&"Failed to resolve sources: %s".formatted(e));
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		let mut has_error: bool = false;
		for dep in dependencies {
			System::out.println("=> " + dep);
			let r1 = 'try1: {
				if let Err(e) = transpiler.add_maven_dependency(dep) {
					return Err(e);
				};
				break 'try1 Ok(());
			};
			match r1 {
				Err(e) if java::lang::instance_of::<Exception>(e) => {
					transpiler.diagnostics.error_every_time(&e.toString());
					has_error = true;
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		if has_error {
			return;
		}
		for source in source_files {
			System::out.printf("=> %s\n", source);
			transpiler.add_source_directory(source);
		}
		System::out.printf("==> Processing %s crates...\n", &transpiler.crates.size());
		transpiler.preanalyze();
		System::out.printf("==> Analyzing %s crates...\n", &transpiler.number_of_tasks_to_analyze());
		transpiler.analyze();
		System::out.printf("==> Generating %s crates...\n", &transpiler.crates.size());
		for jar in transpiler.crates {
			System::out.printf("\t%s\n", jar.name);
		}
		let r2 = 'try2: {
			if let Err(e) = transpiler.generate(&output.toPath()) {
				return Err(e);
			};
			break 'try2 Ok(());
		};
		match r2 {
			Err(e) if java::lang::instance_of::<IOException>(e) => {
				transpiler.diagnostics.error_every_time(&"\tFailed to write: %s".formatted(&e.getLocalizedMessage()));
			},
			Err(_) => (),
			Ok(_) => (),
		}
		System::out.println("==> Done!");
	}

	fn tests(&self, inputs: &[java::io::File]) /* thrown(java.lang.AssertionError) */ {
		let parser: TestParser = TestParser::new(self.language_level);
		Arrays::stream(inputs).forEach(parser::process);
		let mut passed: i32 = 0;
		let mut failed: i32 = 0;
		for test in parser.tests {
			System::out.printf("=== %s ===%n", &test.where().describe());
			// Validate the input Java: parse it and report any problems.
			let java_result: ParseResult<CompilationUnit> = parser.parse(&test.java().text())?;
			if !java_result.is_successful() {
				System::err.printf("%s: invalid Java snippet at line %d, column %d (problem positions are snippet-relative)%n", &test.where().file(), &test.java().line(), &test.java().column());
				for p in java_result.get_problems() {
					System::err.printf("%s%n", p);
				}
			}
			// rustfmt will report invalid syntax, this is critical to ensure our tests expect valid Rust.
			let expected: String = self.rustfmt(&test.rust().text(), test);
			if expected == null || !java_result.is_successful() {
				System::out.printf("--- Java at %s line %d, column %d ---%n", &test.where().file(), &test.java().line(), &test.java().column());
				System::out.println(&test.java().text());
				System::out.printf("--- Rust at %s line %d, column %d ---%n", &test.where().file(), &test.rust().line(), &test.rust().column());
				System::out.println(&test.rust().text());
				failed += 1;
				continue;
			}
			passed += 1;
		}
		System::out.printf("%n%d valid, %d invalid%n", passed, failed);
	}

	/// /// Runs `input` through rustfmt, returning the formatted output or null on failure.
	fn rustfmt(&self, input: &java::lang::String, test: &crate::cli::test_parser::Test) -> java::lang::String {
		let rustfmt_path: String = Paths::get(&System::getProperty("user.home"), ".cargo", "bin", "rustfmt").toString();
		let r0 = 'try0: {
			let process: Process = ProcessBuilder::new(rustfmt_path, "+nightly", "--edition", "2024", "--emit", "stdout").start();
			process.outputWriter().write(input);
			process.outputWriter().close();
			let output: String = process.inputReader().readAllAsString();
			let exit: i32 = process.waitFor();
			if exit != 0 {
				let err: String = process.errorReader().readAllAsString();
				System::err.printf("%s", err);
				unimplemented!();
			}
			return output;
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<IOException>(e) || java::lang::instance_of::<InterruptedException>(e) => {
				if java::lang::instance_of::<InterruptedException>(e) {
					Thread::currentThread().interrupt();
				}
				System::err.printf("RUSTFMT %s (Rust snippet at line %d, column %d; positions are snippet-relative): %s%n", &test.where().describe(), &test.rust().line(), &test.rust().column(), e);
				unimplemented!();
			},
			Err(_) => {
				unimplemented!();
			},
			Ok(_) => {
				return output;
			}
		}
	}

	pub fn run(&self) {}
}

impl java::lang::Runnable for Main {}