use javaparser_core::com::github::javaparser::ParseResult;
use javaparser_core::com::github::javaparser::ParserConfiguration;
use javaparser_core::com::github::javaparser::Problem;
use javaparser_core::com::github::javaparser::StaticJavaParser;
use javaparser_core::com::github::javaparser::ast::CompilationUnit;
use crate::java2rust::JavaTranspiler;
use crate::java2rust::RustJar;
use picocli::CommandLine;
use picocli::CommandLine::Option;
use picocli::CommandLine::Parameters;
use java::io::File;
use java::io::IOException;
use java::nio::file::Paths;
use java::util::Arrays;

pub struct Main {
	language_level: LanguageLevel = ParserConfiguration::LanguageLevel::JAVA_25,
}

impl Main {
	// public: exec-maven-plugin's reflective invocation requires a public main
	pub fn main(args: &[String]) {
		let exit_code: i32 = CommandLine::new(Main::new()).execute(args);
		System::exit(exit_code);
	}

	fn transpile(&self, output: &/* Java */ java::io::File /**/, sources: &[/* Java */ java::io::File /**/], maven: &[String]) /* thrown(java.lang.IllegalArgumentException) */ {
		if output == null {
			return Err(CommandLine.ParameterException::new(CommandLine::new(self), "Missing required parameter: <output>"));
		}
		let config: ParserConfiguration = ParserConfiguration::new();
		config.set_language_level(self.language_level);
		StaticJavaParser::set_configuration(config)?;
		let transpiler: JavaTranspiler = JavaTranspiler::new();
		config.set_symbol_resolver(transpiler::solver);
		for i in 0..sources.length {
			let r0 = 'try0: {
				sources[i] = sources[i].getCanonicalFile();
				break 'try0 Ok(());
			};
			match r0 {
				Err(e @ IOException) => {
					System::err.printf("Failed to resolve sources: %s\n ", e);
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		let mut has_error: bool = false;
		for dep in maven {
			System::out.println(format!("=> {dep}"));
			let r1 = 'try1: {
				if let Err(e) = transpiler.add_maven_dependency(dep) {
					return Err(e);
				};
				break 'try1 Ok(());
			};
			match r1 {
				Err(e @ Exception) => {
					System::err.println(e);
					has_error = true;
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		if has_error {
			return;
		}
		for source in sources {
			System::out.printf("=> %s\n", source);
			transpiler.add_source_directory(source);
		}
		System::out.printf("==> Processing %s Java files...\n", &transpiler.crates.size());
		transpiler.preanalyze();
		System::out.printf("==> Analyzing %s Java files...\n", &transpiler.number_of_tasks_to_analyze());
		transpiler.analyze();
		System::out.printf("==> Generating '%s' crates...\n", &transpiler.crates.size());
		for jar in transpiler.crates {
			System::out.printf("\t%s\n", jar.name);
			let r2 = 'try2: {
				if let Err(e) = jar.generate(&output.toPath()) {
					return Err(e);
				};
				break 'try2 Ok(());
			};
			match r2 {
				Err(e @ IOException) => {
					System::err.printf("\tFailed to write: %s\n", &e.getLocalizedMessage());
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		System::out.println("==> Done!");
	}

	fn tests(&self, inputs: &[/* Java */ java::io::File /**/]) /* thrown(java.lang.AssertionError) */ {
		let parser: TestParser = TestParser::new(self.language_level);
		Arrays::stream(inputs).forEach(parser::process);
		let mut passed: i32 = 0;
		let mut failed: i32 = 0;
		for test in parser.tests {
			System::out.printf("=== %s.%s.%d ===%n", &test.suite(), &test.name(), &test.ordinal());
			// Validate the input Java: parse it and report any problems.
			let java_result: ParseResult<CompilationUnit> = parser.parse(&test.java())?;
			if !java_result.is_successful() {
				for p in java_result.get_problems() {
					System::err.printf("%s%n", p);
				}
			}
			// rustfmt will report invalid syntax, this is critical to ensure our tests expect valid Rust.
			let expected: String = self.rustfmt(&test.rust(), test);
			if expected == null || !java_result.is_successful() {
				System::out.println("--- Java ---");
				System::out.println(&test.java());
				System::out.println("--- Rust ---");
				System::out.println(&test.rust());
				failed += 1;
				continue;
			}
			passed += 1;
		}
		System::out.printf("%n%d valid, %d invalid%n", passed, failed);
	}

	/// /// Runs `input` through rustfmt, returning the formatted output or null on failure.
	fn rustfmt(&self, input: String, test: &/* Java */ cli::TestParser::Test /**/) -> String {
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
			Err(e @ (IOException | InterruptedException)) => {
				if e instanceof InterruptedException {
					Thread::currentThread().interrupt();
				}
				System::err.printf("RUSTFMT %s.%s.%d: %s%n", &test.suite(), &test.name(), &test.ordinal(), e);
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

impl /* Java */ java::lang::Runnable /**/ for Main {}