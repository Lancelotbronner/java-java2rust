use javaparser_core::com::github::javaparser::Position;
use javaparser_core::com::github::javaparser::Range;
use javaparser_core::com::github::javaparser::ast::CompilationUnit;
use javaparser_core::com::github::javaparser::ast::ImportDeclaration;
use javaparser_core::com::github::javaparser::ast::Node;
use javaparser_core::com::github::javaparser::ast::PackageDeclaration;
use javaparser_core::com::github::javaparser::ast::body;
use javaparser_core::com::github::javaparser::ast::comments::Comment;
use javaparser_core::com::github::javaparser::ast::expr;
use javaparser_core::com::github::javaparser::ast::stmt::ThrowStmt;
use javaparser_core::com::github::javaparser::ast::visitor::VoidVisitorAdapter;
use javaparser_core::com::github::javaparser::resolution::UnsolvedSymbolException;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedClassDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedValueDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedType;
use java::util::ArrayDeque;
use java::util::Deque;
use java::util::HashMap;
use java::util::List;
use java::util::Map;
use java::util::Objects;
use java::util::Optional;
use java::util::Stack;

pub trait DeclVisitor: com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter {
	fn get_parent_orphans(&self, item: &java2rust::rust_item::RustItem) -> Vec<com::github::javaparser::ast::comments::comment::Comment>;
	/// /// The JavaParser AST drops the `;` that separates an enum's constants
	/// /// from its members; recover it from the source text (a `;` before the
	/// /// next `}` after the last constant).
	fn enum_semicolon(&self, n: &com::github::javaparser::ast::body::enum_declaration::EnumDeclaration) -> bool;
	fn anon_name(&mut self) -> String;
}

pub struct DeclVisitor {
	transpiler: java2rust::java_transpiler::JavaTranspiler,
	modules: /* Java */ java::util::Stack /**/,
	items: /* Java */ java::util::Stack /**/,
	fields: /* Java */ java::util::Stack /**/,
	functions: /* Java */ java::util::Stack /**/,
	orphan_cursors: HashMap<java2rust::rust_item::RustItem, i32>,
	is_mutable_scope: bool,
	source: String,
	anon_count: i32,
}

impl com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter for DeclVisitor {
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
	fn visit(&mut self, n: &com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: ()) {
		self.is_mutable_scope = true;
		n.get_target().accept(self, arg);
		self.is_mutable_scope = false;
		n.get_value().accept(self, arg);
	}
}

impl java2rust::decl_visitor::DeclVisitor for DeclVisitor {
	fn get_parent_orphans(&self, item: &java2rust::rust_item::RustItem) -> Vec<com::github::javaparser::ast::comments::comment::Comment> {
		// RustAnonClass has no Java declaration node.
		if item instanceof RustClass && c.java != null {
			return c.java.get_orphan_comments();
		}
		if item instanceof RustInterface {
			return i.java.get_orphan_comments();
		}
		if item instanceof RustEnum {
			return e.java.get_orphan_comments();
		}
		return List::of();
	}
	/// /// The JavaParser AST drops the `;` that separates an enum's constants
	/// /// from its members; recover it from the source text (a `;` before the
	/// /// next `}` after the last constant).
	fn enum_semicolon(&self, n: &com::github::javaparser::ast::body::enum_declaration::EnumDeclaration) -> bool {
		if self.source == null || n.get_entries().is_empty() || !n.get_range().isPresent() {
			return false;
		}
		let range: Range = n.get_range().get();
		let to: i32 = Math::min(&java2rust::decl_visitor::DeclVisitor::offset(self.source, range.end), &self.source.length());
		let mut from: i32 = 0;
		let entry: Range = n.get_entries().get_last().get().get_range().orElse(null);
		if entry != null {
			from = Math::min(&java2rust::decl_visitor::DeclVisitor::offset(self.source, entry.end), to);
		}
		for i in from..to {
			let c: char = self.source.charAt(i);
			if c == ';' {
				return true;
			}
			if c == '}' {
				return false;
			}
		}
		return false;
	}
	fn anon_name(&mut self) -> String {
		self.anon_count += 1;
		return if self.anon_count == 1 { "Anon" } else { "Anon_%d".formatted(self.anon_count) };
	}
}

impl DeclVisitor {
	pub fn new(transpiler: &java2rust::java_transpiler::JavaTranspiler, module: &java2rust::rust_package::RustPackage, source: String) -> java2rust::decl_visitor::DeclVisitor {
		self.transpiler = transpiler;
		self.source = source;
		self.modules.push(module);
	}

	/// /// The direct superclass declaration (`java.lang.Object` may still match).
	fn superclass(c: &com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration) -> /* Java */ java::util::Optional /**/ {
		return c.get_super_class().flatMap(|t| t.get_type_declaration().map(|d| d as ResolvedClassDeclaration)).filter(|d| d instanceof ResolvedClassDeclaration);
	}

	fn offset(source: String, p: &com::github::javaparser::position::Position) -> i32 {
		let mut off: i32 = 0;
		let mut line: i32 = 1;
		{
			let mut i: i32 = 0;
			while i < source.length() && line < p.line {
				if source.charAt(i) == '\n' {
					line += 1;
				}
				off = i + 1;
				i += 1;
			}
		}
		return off + p.column - 1;
	}
}

impl com::github::javaparser::ast::visitor::void_visitor::VoidVisitor for DeclVisitor {}