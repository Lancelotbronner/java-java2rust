use crate::com::github::javaparser::ast::observer::*;
use java::lang::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;

/// An Observer for an AST element (either a Node or a NodeList).
pub trait AstObserver {
	/// The value of a property is changed
	/// @param observedNode owner of the property
	/// @param property property changed
	/// @param oldValue value of the property before the change
	/// @param newValue value of the property after the change
	fn property_change(&self, observed_node: &Node, property: &ObservableProperty, old_value: &Object, new_value: &Object);

	/// The parent of a node is changed
	/// @param observedNode node of which the parent is changed
	/// @param previousParent previous parent
	/// @param newParent new parent
	fn parent_change(&self, observed_node: &Node, previous_parent: &Node, new_parent: &Node);

	/// A list is changed
	/// @param observedNode list changed
	/// @param type type of change
	/// @param index position at which the changed occurred
	/// @param nodeAddedOrRemoved element added or removed
	fn list_change(&self, observed_node: &NodeList, r#type: &ListChangeType, index: i32, node_added_or_removed: &Node);

	fn list_replacement(&self, observed_node: &NodeList, index: i32, old_node: &Node, new_node: &Node);
}

/// Type of change occurring on a List
enum ListChangeType {
	Addition,
	Removal
}