use javaparser_core::com::github::javaparser::java_parser::JavaParser;
use javaparser_core::com::github::javaparser::parse_result::ParseResult;
use javaparser_core::com::github::javaparser::problem::Problem;
use javaparser_core::com::github::javaparser::static_java_parser::StaticJavaParser;
use javaparser_core::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::resolution::symbol_resolver::SymbolResolver;
// use org::jspecify::annotations::Nullable;  // no such package in this run
use java::io::IOException;
use java::nio::file::Files;
use java::nio::file::Path;
use java::util::StringJoiner;

pub struct RustUnit {
	jar: crate::java2rust::rust_jar::RustJar,
	path: java::nio::file::Path,
	pkg: crate::java2rust::rust_package::RustPackage,
	java: javaparser_core::com::github::javaparser::parse_result::ParseResult,
	source: java::lang::String,
}

impl RustUnit {
	pub fn new(jar: &crate::java2rust::rust_jar::RustJar, pkg: &crate::java2rust::rust_package::RustPackage, path: &java::nio::file::Path) /* thrown(java.lang.AssertionError | java.io.IOException) */ -> crate::java2rust::rust_unit::RustUnit {
		let mut self_ = RustUnit {
			jar: null,
			path: null,
			pkg: null,
			java: null,
			source: null,
		};

		let parser: JavaParser = JavaParser::new(&StaticJavaParser::get_parser_configuration());
		RustUnit::new(jar, path, pkg, &parser.parse(path)?);
		self_
	}

	pub fn new(jar: &crate::java2rust::rust_jar::RustJar, path: &java::nio::file::Path, pkg: &crate::java2rust::rust_package::RustPackage, java: &javaparser_core::com::github::javaparser::parse_result::ParseResult) -> crate::java2rust::rust_unit::RustUnit {
		let mut self_ = RustUnit {
			jar: null,
			path: null,
			pkg: null,
			java: null,
			source: null,
		};

		self_.jar = jar;
		self_.path = path;
		self_.pkg = pkg;
		self_.java = java;
		// The parsed unit carries its file, so a diagnostic about any node in it
		// can name the source the node was printed from.
		java.get_result().ifPresent(|unit: &CompilationUnit| {
			unit.set_data(crate::java2rust::rust_data::RustData::UNIT_PATH, path);
			// file still transpiles and its problems print as "// FIXME:" from {@link toString}.
			if !java.is_successful() {
				StaticJavaParser::get_parser_configuration().get_symbol_resolver().ifPresent(|solver: &SymbolResolver| unit.set_data(javaparser_core::com::github::javaparser::ast::node::Node::SYMBOL_RESOLVER_KEY, solver));
			}
		});
		// renders, so it also goes to {@link Diagnostics} (file + javaparser's position).
		for problem in java.get_problems() {
			jar.diagnostics.error(&"%s: parse problem: %s".formatted(path, &problem.get_verbose_message()));
		}
		self_
	}

	pub fn preanalyze(&self, transpiler: &crate::java2rust::java_transpiler::JavaTranspiler) {
		if self.java.get_result().isEmpty() {
			return;
		}
		let mut src: String = self.source;
		if src == null {
			let r0 = 'try0: {
				src = Files::readString(self.path);
				break 'try0 Ok(());
			};
			match r0 {
				Err(e) if java::lang::instance_of::<IOException>(e) => {
					src = "";
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		self.java.get_result().get().accept(DeclVisitor::new(transpiler, self.pkg, src), null);
	}

	pub fn is_successful(&self) -> bool {
		return self.java.is_successful();
	}

	pub fn has_problems(&self) -> bool {
		return !self.java.is_successful();
	}

	pub fn to_string(&self) -> java::lang::String {
		let problems: StringJoiner = StringJoiner::new("\n");
		for problem in self.java.get_problems() {
			problems.add(&"// FIXME: %s".formatted(&problem.get_verbose_message()));
		}
		let problems_string: String = problems.toString();
		let sb: StringBuilder = StringBuilder::new(&self.pkg.to_string());
		if !sb.isEmpty() && !problems_string.isEmpty() {
			sb.append("\n\n");
		}
		sb.append(problems_string);
		return sb.toString();
	}
}