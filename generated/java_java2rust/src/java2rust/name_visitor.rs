use javaparser_core::com::github::javaparser::ast::expr::DoubleLiteralExpr;
use javaparser_core::com::github::javaparser::ast::expr::IntegerLiteralExpr;
use javaparser_core::com::github::javaparser::ast::expr::LongLiteralExpr;
use javaparser_core::com::github::javaparser::ast::visitor::VoidVisitorAdapter;
use commons_lang3::org::apache::commons::lang3::Strings;

/// Created by aschoerk on 30.04.16.
pub trait NameVisitor: com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter {
	fn remove_plus_and_suffix(&self, mut value: String, search_strings: &[/* Java */ java::lang::CharSequence /**/]) -> String;
}

pub struct NameVisitor;

impl com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter for NameVisitor {
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &java2rust::java_transpiler::JavaTranspiler) /* thrown(java.lang.AssertionError) */ {
		let is_float: bool = Strings::org::apache::commons::lang3::strings::Strings::CI.ends_with(&n.get_value(), "f");
		let value: String = self.remove_plus_and_suffix(&n.get_value(), "d", "D", "f", "F");
		n.set_value(value)?;
		super.visit(n, arg);
	}
}

impl java2rust::name_visitor::NameVisitor for NameVisitor {
	fn remove_plus_and_suffix(&self, mut value: String, search_strings: &[/* Java */ java::lang::CharSequence /**/]) -> String {
		if value.startsWith("+") {
			value = value.substring(1);
		}
		if Strings::org::apache::commons::lang3::strings::Strings::CS.ends_with_any(value, search_strings) {
			value = value.substring(0, value.length() - 1);
		}
		return value;
	}
}

impl com::github::javaparser::ast::visitor::void_visitor::VoidVisitor for NameVisitor {}