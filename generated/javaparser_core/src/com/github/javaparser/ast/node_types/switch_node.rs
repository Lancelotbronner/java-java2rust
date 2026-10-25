use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::NodeList;
use crate::com::github::javaparser::ast::comments::Comment;
use crate::com::github::javaparser::ast::expr::Expression;
use crate::com::github::javaparser::ast::stmt::SwitchEntry;
use java::util::Optional;

/// The common interface of {@link com.github.javaparser.ast.expr.SwitchExpr} and {@link com.github.javaparser.ast.stmt.SwitchStmt}
pub trait SwitchNode {
	fn get_entries(&self) -> com::github::javaparser::ast::node_list::NodeList;

	fn get_entry(&self, i: i32) -> com::github::javaparser::ast::stmt::switch_entry::SwitchEntry;

	fn get_selector(&self) -> com::github::javaparser::ast::expr::expression::Expression;

	fn set_entries(&self, entries: &com::github::javaparser::ast::node_list::NodeList) -> com::github::javaparser::ast::node_types::switch_node::SwitchNode;

	fn set_selector(&self, selector: &com::github::javaparser::ast::expr::expression::Expression) -> com::github::javaparser::ast::node_types::switch_node::SwitchNode;

	fn remove(&self, node: &com::github::javaparser::ast::node::Node) -> bool;

	fn clone(&self) -> com::github::javaparser::ast::node_types::switch_node::SwitchNode;

	fn replace(&self, node: &com::github::javaparser::ast::node::Node, replacement_node: &com::github::javaparser::ast::node::Node) -> bool;

	fn get_comment(&self) -> /* Java */ java::util::Optional /**/;

	/// @return true if there are no labels or anything contained in this switch.
	fn is_empty(&self) -> bool {
		return self.get_entries().is_empty();
	}
}