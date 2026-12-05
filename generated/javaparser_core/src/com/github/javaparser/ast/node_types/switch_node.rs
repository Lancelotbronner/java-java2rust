use crate::com::github::javaparser::ast::node_types::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::comments::comment::Comment;
use crate::com::github::javaparser::ast::expr::expression::Expression;
use crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry;
use java::util::Optional;

/// The common interface of {@link com.github.javaparser.ast.expr.SwitchExpr} and {@link com.github.javaparser.ast.stmt.SwitchStmt}
pub trait SwitchNode {
	fn get_entries(&self) -> NodeList;

	fn get_entry(&self, i: i32) -> SwitchEntry;

	fn get_selector(&self) -> Expression;

	fn set_entries(&self, entries: &NodeList) -> SwitchNode;

	fn set_selector(&self, selector: &Expression) -> SwitchNode;

	fn remove(&self, node: &Node) -> bool;

	fn clone(&self) -> SwitchNode;

	fn replace(&self, node: &Node, replacement_node: &Node) -> bool;

	fn get_comment(&self) -> Optional;

	/// @return true if there are no labels or anything contained in this switch.
	fn is_empty(&self) -> bool {
		return self.get_entries().is_empty();
	}
}