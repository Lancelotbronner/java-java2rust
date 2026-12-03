use javaparser_core::com::github::javaparser::static_java_parser::StaticJavaParser::parse;
use javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demandParentNode;
use java::util::Comparator::comparing;
use javaparser_core::com::github::javaparser::static_java_parser::StaticJavaParser;
use javaparser_core::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use javaparser_core::com::github::javaparser::ast::import_declaration::ImportDeclaration;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::package_declaration::PackageDeclaration;
use javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
use javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration;
use javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
use javaparser_core::com::github::javaparser::ast::expr::expression::Expression;
use javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr;
use javaparser_core::com::github::javaparser::ast::stmt::statement::Statement;
use javaparser_core::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use java::io::IOException;
use java::io::PrintStream;
use java::nio::file::FileVisitResult;
use java::nio::file::Files;
use java::nio::file::Path;
use java::nio::file::SimpleFileVisitor;
use java::nio::file::attribute::BasicFileAttributes;
use java::util::ArrayList;
use java::util::List;

/// Resolves resolvable nodes from one or more source files, and reports the results.
/// It is mainly intended as an example usage of JavaSymbolSolver.
/// @author Federico Tomassetti
pub struct SourceFileInfoExtractor {
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	successes: i32,
	failures: i32,
	unsupported: i32,
	print_file_name: bool,
	out: java::io::PrintStream,
	err: java::io::PrintStream,
	verbose: bool,
}

impl SourceFileInfoExtractor {
	pub fn new(type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::source_file_info_extractor::SourceFileInfoExtractor {
		let mut self_ = SourceFileInfoExtractor {
			type_solver: null,
			successes: 0,
			failures: 0,
			unsupported: 0,
			print_file_name: true,
			out: System::out,
			err: System::err,
			verbose: false,
		};

		self_.typeSolver = type_solver;
		// We must initialise the symbol resolver in the parser configuration in order to resolve expressions.
		StaticJavaParser::get_parser_configuration().set_symbol_resolver(JavaSymbolSolver::new(type_solver));
		self_
	}

	pub fn set_verbose(&mut self, verbose: bool) {
		self.verbose = verbose;
	}

	pub fn set_print_file_name(&mut self, print_file_name: bool) {
		self.printFileName = print_file_name;
	}

	pub fn set_out(&mut self, out: &java::io::PrintStream) {
		self.out = out;
	}

	pub fn set_err(&mut self, err: &java::io::PrintStream) {
		self.err = err;
	}

	pub fn get_successes(&self) -> i32 {
		return self.successes;
	}

	pub fn get_unsupported(&self) -> i32 {
		return self.unsupported;
	}

	pub fn get_failures(&self) -> i32 {
		return self.failures;
	}

	fn solve_type_decl(&self, node: &javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration) /* thrown(java.lang.UnsupportedOperationException) */ {
		let type_declaration: ResolvedTypeDeclaration = JavaParserFacade::get(self.type_solver).get_type_declaration(node);
		if type_declaration.is_class() {
			self.out.println("\n[ Class " + type_declaration.get_qualified_name() + " ]");
			for sc in type_declaration.as_class()?.get_all_super_classes() {
				self.out.println("  superclass: " + sc.get_qualified_name());
			}
			for sc in type_declaration.as_class()?.get_all_interfaces() {
				self.out.println("  interface: " + sc.get_qualified_name());
			}
		}
	}

	fn solve(&mut self, node: &javaparser_core::com::github::javaparser::ast::node::Node) /* thrown(java.lang.IllegalStateException | java.lang.NullPointerException | java.lang.RuntimeException | java.lang.UnsupportedOperationException) */ {
		if java::lang::instance_of::<ClassOrInterfaceDeclaration>(node) {
			self.solve_type_decl(node as ClassOrInterfaceDeclaration)?;
		} else if java::lang::instance_of::<Expression>(node) {
			let parent_node: Node = javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node);
			if java::lang::instance_of::<ImportDeclaration>(parent_node) || java::lang::instance_of::<Expression>(parent_node) || java::lang::instance_of::<MethodDeclaration>(parent_node) || java::lang::instance_of::<PackageDeclaration>(parent_node) {
				// skip
				return;
			}
			if java::lang::instance_of::<Statement>(parent_node) || java::lang::instance_of::<VariableDeclarator>(parent_node) || java::lang::instance_of::<SwitchEntry>(parent_node) {
				let r0 = 'try0: {
					let r#ref: ResolvedType = match JavaParserFacade::get(self.type_solver).get_type(node) {
						Err(e) => break 'try0 Err(e),
						Ok(s) => s,
					};
					self.out.println("  Line " + self.line_nr(node) + ") " + node + " ==> " + r#ref.describe());
					self.successes += 1;
					break 'try0 Ok(());
				};
				match r0 {
					Err(upe) if java::lang::instance_of::<UnsupportedOperationException>(upe) => {
						self.unsupported += 1;
						self.err.println(&upe.getMessage());
						break 'try0 Err(upe);
					},
					Err(re) if java::lang::instance_of::<RuntimeException>(re) => {
						self.failures += 1;
						self.err.println(&re.getMessage());
						return Err(re);
					},
					Err(_) => (),
					Ok(_) => (),
				}
			}
		}
	}

	fn solve_method_calls(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) {
		if java::lang::instance_of::<MethodCallExpr>(node) {
			self.out.println("  Line " + self.line_nr(node) + ") " + node + " ==> " + self.to_string(node as MethodCallExpr));
		}
		for child in node.get_child_nodes() {
			self.solve_method_calls(child);
		}
	}

	fn to_string(&self, node: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr) -> java::lang::String {
		let r0 = 'try0: {
			return self.to_string(&JavaParserFacade::get(self.type_solver).solve(node));
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<Exception>(e) => {
				if self.verbose {
					System::err.println("Error resolving call at L" + self.line_nr(node) + ": " + node);
					e.printStackTrace();
				}
				return "ERROR";
			},
			Err(_) => {
				return "ERROR";
			},
			Ok(_) => {
				return self.to_string(&JavaParserFacade::get(self.type_solver).solve(node));
			}
		}
	}

	fn to_string(&self, method_declaration_symbol_reference: &javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference) -> java::lang::String {
		if method_declaration_symbol_reference.is_solved() {
			return method_declaration_symbol_reference.get_corresponding_declaration().get_qualified_signature();
		}
		return "UNSOLVED";
	}

	fn collect_all_nodes(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> java::util::List {
		let nodes: List = ArrayList::new();
		node.walk(nodes::add)?;
		nodes.sort(&java::util::Comparator::comparing(|n| n.get_begin().get()));
		return nodes;
	}

	pub fn solve(&self, path: &java::nio::file::Path) /* thrown(java.io.IOException) */ {
		Files::walkFileTree(path, Anon::new());
	}

	pub fn solve_method_calls(&self, path: &java::nio::file::Path) /* thrown(java.io.IOException) */ {
		Files::walkFileTree(path, Anon_2::new());
	}

	fn line_nr(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> i32 {
		return node.get_range().map(|range| range.begin.line).orElseThrow(IllegalStateException::new);
	}
}

struct Anon;

impl Anon {
	pub fn visit_file(&mut self, file: &java::nio::file::Path, attrs: &java::nio::file::attribute::BasicFileAttributes) -> java::nio::file::FileVisitResult {
		if file.toString().endsWith(".java") {
			if print_file_name {
				out.println("- parsing " + file.toAbsolutePath());
			}
			let cu: CompilationUnit = javaparser_core::com::github::javaparser::static_java_parser::StaticJavaParser::parse(file)?;
			let nodes: List = self.collect_all_nodes(cu)?;
			nodes.forEach(|n| self.solve(n)?);
		}
		return FileVisitResult::CONTINUE;
	}
}

struct Anon_2;

impl Anon_2 {
	pub fn visit_file(&self, file: &java::nio::file::Path, attrs: &java::nio::file::attribute::BasicFileAttributes) -> java::nio::file::FileVisitResult {
		if file.toString().endsWith(".java") {
			if print_file_name {
				out.println("- parsing " + file.toAbsolutePath());
			}
			let cu: CompilationUnit = javaparser_core::com::github::javaparser::static_java_parser::StaticJavaParser::parse(file)?;
			self.solve_method_calls(cu);
		}
		return FileVisitResult::CONTINUE;
	}
}