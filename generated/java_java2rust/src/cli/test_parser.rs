use javaparser_core::com::github::javaparser::java_parser::JavaParser;
use javaparser_core::com::github::javaparser::parse_result::ParseResult;
use javaparser_core::com::github::javaparser::parser_configuration::ParserConfiguration;
use javaparser_core::com::github::javaparser::problem::Problem;
use javaparser_core::com::github::javaparser::position::Position;
use javaparser_core::com::github::javaparser::range::Range;
use javaparser_core::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
use javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration;
use javaparser_core::com::github::javaparser::ast::body::type_declaration::TypeDeclaration;
use javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
use javaparser_core::com::github::javaparser::ast::expr;
use java::io::File;
use java::io::IOException;
use java::nio::file::Files;
use java::nio::file::Path;
use java::util;

/// /// Extracts (java, rust) pairs from java2rust JUnit test files.
/// /// For every assertConversion(...) call in each test method, records the Java and Rust snippets
/// /// together with the position of the literal each came from, so a tool can point at — and rewrite —
/// /// a snippet in its test file.
pub struct TestParser {
	parser: javaparser_core::com::github::javaparser::java_parser::JavaParser,
	tests: java::util::List,
}

impl TestParser {
	pub fn new(language_level: &LanguageLevel) -> crate::cli::test_parser::TestParser {
		let mut self_ = TestParser {
			parser: null,
			tests: null,
		};

		let config = ParserConfiguration::new().set_language_level(language_level);
		self_.parser = JavaParser::new(config);
		self_
	}

	/// /// Parses a Java snippet, returning the result (including any problems).
	pub fn parse(&mut self, java: &java::lang::String) -> javaparser_core::com::github::javaparser::parse_result::ParseResult {
		return self.parser.parse(java)?;
	}

	pub fn process(&mut self, file: &java::io::File) /* thrown(java.lang.AssertionError | java.lang.IllegalArgumentException) */ {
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
			Err(e) if java::lang::instance_of::<IOException>(e) => {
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
		// Offsets where each line of the file begins, to turn a line:column into an offset in
		// `contents` — which is what makes a snippet rewritable in place.
		let line_start: [i32; _] = crate::cli::test_parser::TestParser::line_offsets(contents);
		for r#type in cu.get_types() {
			if !(java::lang::instance_of::<ClassOrInterfaceDeclaration>(r#type)) {
				continue;
			}
			for method in cl.get_methods() {
				let mut k: i32 = 0;
				let vars = HashMap::new();
				let name: String = method.get_name_as_string();
				for v in match method.find_all(java::lang::class_of::<VariableDeclarator>()) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				} {
					if v.get_initializer().isPresent() {
						if java::lang::instance_of::<TextBlockLiteralExpr>(v.get_initializer().get()) {
							vars.put(&v.get_name_as_string(), &crate::cli::test_parser::TestParser::snippet(t.get_value() + "\n", t, contents, line_start));
						}else if java::lang::instance_of::<StringLiteralExpr>(v.get_initializer().get()) {
							vars.put(&v.get_name_as_string(), &crate::cli::test_parser::TestParser::snippet(s.get_value() + "\n", s, contents, line_start));
						}
					}
				}
				for call in match method.find_all(java::lang::class_of::<MethodCallExpr>()) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				} {
					if !"assertConversion".equals(&call.get_name_as_string()) {
						continue;
					}
					let call_args: List = call.get_arguments();
					if call_args.size() != 2 {
						System::err.printf("WARN %s:%d: expected 2 args but got %d", path, &crate::cli::test_parser::TestParser::call_line(call), &call_args.size());
						continue;
					}
					let r#where: Where = Where::new(&path.toString(), &crate::cli::test_parser::TestParser::call_line(call), suite, name, k);
					let java: Snippet = crate::cli::test_parser::TestParser::arg_snippet(&call_args.get(0), r#where, "java", vars, contents, line_start);
					let rust: Snippet = crate::cli::test_parser::TestParser::arg_snippet(&call_args.get(1), r#where, "rust", vars, contents, line_start);
					if java == null || rust == null {
						continue;
					}
					let test: Test = Test::new(r#where, java, rust);
					self.tests.add(test);
					k += 1;
				}
			}
		}
	}

	/// /// Resolves a call argument to the snippet it holds, following a local variable back to the
	/// /// literal its value came from.
	fn arg_snippet(arg: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, r#where: &crate::cli::test_parser::Where, kind: &java::lang::String, vars: &java::util::Map, contents: &java::lang::String, line_start: &[i32]) -> crate::cli::test_parser::Snippet {
		if java::lang::instance_of::<NameExpr>(arg) {
			let v: Snippet = vars.get(&n.get_name_as_string());
			if v == null {
				System::err.printf("%s (%s): unresolved variable: %s%n", &r#where.describe(), kind, &n.get_name_as_string());
			}
			return v;
		}
		if java::lang::instance_of::<TextBlockLiteralExpr>(arg) {
			return crate::cli::test_parser::TestParser::snippet(t.translate_escapes() + "\n", t, contents, line_start);
		}
		if java::lang::instance_of::<StringLiteralExpr>(arg) {
			return crate::cli::test_parser::TestParser::snippet(TextBlockLiteralExpr::new(&s.get_value()).translate_escapes() + "\n", s, contents, line_start);
		}
		System::err.printf("%s (%s): non-literal arg: %s%n", &r#where.describe(), kind, &arg.getClass().getSimpleName());
		unimplemented!();
	}

	/// /// Pairs a snippet with the range its literal occupies in the file: `start` is the offset of the
	/// /// literal first character, `end` one past the last, so the raw literal with its delimiters is
	/// /// `contents.substring(start, end)`.
	fn snippet(text: &java::lang::String, literal: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, contents: &java::lang::String, line_start: &[i32]) -> crate::cli::test_parser::Snippet {
		let range: Optional = literal.get_range();
		if range.isEmpty() {
			return Snippet::new(&crate::cli::test_parser::TestParser::canonical(text), 0, 0, -1, -1);
		}
		let at: Range = range.get();
		return Snippet::new(&crate::cli::test_parser::TestParser::canonical(text), at.begin.line, at.begin.column, &crate::cli::test_parser::TestParser::offset(line_start, at.begin), crate::cli::test_parser::TestParser::offset(line_start, at.end) + 1);
	}

	/// /// A snippet as the tests compare it: trimmed, with exactly one trailing newline. A text block
	/// /// may already end in a line terminator (or carry trailing indentation), hence the round trip.
	fn canonical(text: &java::lang::String) -> java::lang::String {
		return text.stripTrailing() + "\n";
	}

	/// /// The offset in the file of a (1-based) line:column position.
	fn offset(line_start: &[i32], at: &javaparser_core::com::github::javaparser::position::Position) -> i32 {
		return line_start[at.line - 1] + at.column - 1;
	}

	/// /// The line an assertConversion call sits on, for the warnings.
	fn call_line(call: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr) -> i32 {
		return call.get_range().map(|r| r.begin.line).orElse(0);
	}

	/// /// `lineStart[n - 1]` is the offset in the file where line `n` begins.
	fn line_offsets(contents: &java::lang::String) -> &[i32] {
		let starts: List = ArrayList::new(1);
		starts.add(0);
		for i in 0..contents.length() {
			if contents.charAt(i) == '\n' {
				starts.add(i + 1);
			}
		}
		let offsets: [i32; starts.size()] = [0; starts.size()];
		for i in 0..starts.size() {
			offsets[i] = starts.get(i);
		}
		return offsets;
	}
}

#[derive(Debug, Hash, Eq, PartialEq)]
pub struct Test {
	r#where: crate::cli::test_parser::Where,
	java: crate::cli::test_parser::Snippet,
	rust: crate::cli::test_parser::Snippet,
}

#[derive(Debug, Hash, Eq, PartialEq)]
pub struct Snippet {
	text: java::lang::String,
	line: i32,
	column: i32,
	start: i32,
	end: i32,
}

#[derive(Debug, Hash, Eq, PartialEq)]
pub struct Where {
	file: java::lang::String,
	line: i32,
	suite: java::lang::String,
	name: java::lang::String,
	ordinal: i32,
}

impl Where {
	pub fn describe(&self) -> java::lang::String {
		return "%s:%d %s.%s #%d".formatted(self.file, self.line, self.suite, self.name, self.ordinal);
	}
}