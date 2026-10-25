use javaparser_core::com::github::javaparser::JavaParser;
use javaparser_core::com::github::javaparser::ParseResult;
use javaparser_core::com::github::javaparser::ParserConfiguration;
use javaparser_core::com::github::javaparser::Problem;
use javaparser_core::com::github::javaparser::ast::CompilationUnit;
use javaparser_core::com::github::javaparser::ast::body::ClassOrInterfaceDeclaration;
use javaparser_core::com::github::javaparser::ast::body::MethodDeclaration;
use javaparser_core::com::github::javaparser::ast::body::TypeDeclaration;
use javaparser_core::com::github::javaparser::ast::body::VariableDeclarator;
use javaparser_core::com::github::javaparser::ast::expr;
use java::io::File;
use java::io::IOException;
use java::nio::file::Files;
use java::nio::file::Path;
use java::util;

/// /// Extracts (java, rust) pairs from java2rust JUnit test files.
/// /// For every assertConversion(...) call in each test method, records the Java and Rust snippets.
pub struct TestParser {
	parser: com::github::javaparser::java_parser::JavaParser,
	tests: Vec</* Java */ cli::TestParser::Test /**/>,
}

impl TestParser {
	pub fn new(language_level: &LanguageLevel) -> cli::test_parser::TestParser {
		let config = ParserConfiguration::new().set_language_level(language_level);
		self.parser = JavaParser::new(config);
	}

	/// /// Parses a Java snippet, returning the result (including any problems).
	pub fn parse(&self, java: String) -> com::github::javaparser::parse_result::ParseResult {
		return self.parser.parse(java)?;
	}

	pub fn process(&self, file: &/* Java */ java::io::File /**/) /* thrown(java.lang.AssertionError) */ {
		let items: [File; _] = file.listFiles();
		if items != null {
			for item in items {
				self.process(item)?;
			}
			return;
		}
		if !file.getName().endsWith(".java") {
			return;
		}
		let path: Path = file.toPath();
		let suite: String = file.getName().replace(".java", "");
		let mut contents: String;
		let r0 = 'try0: {
			contents = Files::readString(path);
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ IOException) => {
				System::err.printf("PARSE %s: %s%n", suite, e);
				return;
			},
			Err(_) => {
				return;
			},
			Ok(_) => (),
		}
		let result: ParseResult<CompilationUnit> = match self.parser.parse(contents) {
			Err(e) => break 'try0 Err(e),
			Ok(s) => s,
		};
		if !result.is_successful() || result.get_result().isEmpty() {
			for p in result.get_problems() {
				System::err.printf("PARSE %s: %s%n", suite, p);
			}
			return;
		}
		let cu: CompilationUnit = result.get_result().get();
		for type_ in cu.get_types() {
			if !(type_ instanceof ClassOrInterfaceDeclaration) {
				continue;
			}
			for method in cl.get_methods() {
				let mut k: i32 = 0;
				let vars = HashMap<String, String>::new();
				let name: String = method.get_name_as_string();
				for v in method.find_all(VariableDeclarator.class) {
					if v.get_initializer().isPresent() {
						if v.get_initializer().get() instanceof TextBlockLiteralExpr {
							vars.put(&v.get_name_as_string(), format!("{a0 = t.get_value()}\n"));
						}else if v.get_initializer().get() instanceof StringLiteralExpr {
							vars.put(&v.get_name_as_string(), format!("{a0 = s.get_value()}\n"));
						}
					}
				}
				for call in method.find_all(MethodCallExpr.class) {
					if !"assertConversion".equals(&call.get_name_as_string()) {
						continue;
					}
					let call_args: Vec<Expression> = call.get_arguments();
					if call_args.size() != 2 {
						System::err.printf("WARN %s.%s: expected 2 args but got %d", suite, &method.get_name_as_string(), &call_args.size());
						continue;
					}
					let java: String = cli::test_parser::TestParser::arg_text(&call_args.get(0), suite, name, k, "java", vars);
					let rust: String = cli::test_parser::TestParser::arg_text(&call_args.get(1), suite, name, k, "rs", vars);
					if java == null || rust == null {
						continue;
					}
					let test: Test = Test::new(suite, name, k, java, rust);
					self.tests.add(test);
					k += 1;
				}
			}
		}
	}

	fn arg_text(arg: &com::github::javaparser::ast::expr::expression::Expression, cls: String, name: String, k: i32, kind: String, vars: HashMap<String, String>) -> String {
		if arg instanceof NameExpr {
			let v: String = vars.get(&n.get_name_as_string());
			if v == null {
				System::err.printf("WARN %s.%s #%d (%s): unresolved variable: %s%n", cls, name, k, kind, &n.get_name_as_string());
			}
			return v;
		}
		if arg instanceof TextBlockLiteralExpr {
			return format!("{a0 = t.translate_escapes()}\n");
		}
		if arg instanceof StringLiteralExpr {
			return format!("{a0 = TextBlockLiteralExpr::new(&s.get_value()).translate_escapes()}\n");
		}
		System::err.printf("WARN %s.%s #%d (%s): non-literal arg: %s%n", cls, name, k, kind, &arg.getClass().getSimpleName());
		unimplemented!();
	}
}

#[derive(Debug, Hash, Eq, PartialEq)]
pub struct Test;