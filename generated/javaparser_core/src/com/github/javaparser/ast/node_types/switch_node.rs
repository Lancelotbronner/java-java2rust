use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::comments::comment::Comment;
use crate::com::github::javaparser::ast::expr::expression::Expression;
use crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry;
use java::util::Optional;

/// The common interface of {@link com.github.javaparser.ast.expr.SwitchExpr} and {@link com.github.javaparser.ast.stmt.SwitchStmt}
pub trait SwitchNode {
	fn get_entries(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;

	fn get_entry(&self, i: i32) -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry;

	fn get_selector(&self) -> crate::com::github::javaparser::ast::expr::expression::Expression;

	fn set_entries(&self, entries: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::node_types::switch_node::SwitchNode;

	fn set_selector(&self, selector: &crate::com::github::javaparser::ast::expr::expression::Expression) -> crate::com::github::javaparser::ast::node_types::switch_node::SwitchNode;

	fn remove(&self, node: &crate::com::github::javaparser::ast::node::Node) -> bool;

	fn clone(&self) -> crate::com::github::javaparser::ast::node_types::switch_node::SwitchNode;

	fn replace(&self, node: &crate::com::github::javaparser::ast::node::Node, replacement_node: &crate::com::github::javaparser::ast::node::Node) -> bool;

	fn get_comment(&self) -> java::util::Optional;

	/// @return true if there are no labels or anything contained in this switch.
	fn is_empty(&self) -> bool {
		return self.get_entries().is_empty();
	}
}