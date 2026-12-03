use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;

/// An Observer for an AST element (either a Node or a NodeList).
pub trait AstObserver {
	/// The value of a property is changed
	/// @param observedNode owner of the property
	/// @param property property changed
	/// @param oldValue value of the property before the change
	/// @param newValue value of the property after the change
	fn property_change(&self, observed_node: &crate::com::github::javaparser::ast::node::Node, property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, old_value: &java::lang::Object, new_value: &java::lang::Object);

	/// The parent of a node is changed
	/// @param observedNode node of which the parent is changed
	/// @param previousParent previous parent
	/// @param newParent new parent
	fn parent_change(&self, observed_node: &crate::com::github::javaparser::ast::node::Node, previous_parent: &crate::com::github::javaparser::ast::node::Node, new_parent: &crate::com::github::javaparser::ast::node::Node);

	/// A list is changed
	/// @param observedNode list changed
	/// @param type type of change
	/// @param index position at which the changed occurred
	/// @param nodeAddedOrRemoved element added or removed
	fn list_change(&self, observed_node: &crate::com::github::javaparser::ast::node_list::NodeList, r#type: &crate::com::github::javaparser::ast::observer::ast_observer::ListChangeType, index: i32, node_added_or_removed: &crate::com::github::javaparser::ast::node::Node);

	fn list_replacement(&self, observed_node: &crate::com::github::javaparser::ast::node_list::NodeList, index: i32, old_node: &crate::com::github::javaparser::ast::node::Node, new_node: &crate::com::github::javaparser::ast::node::Node);
}

/// Type of change occurring on a List
enum ListChangeType {
	Addition,
	Removal
}