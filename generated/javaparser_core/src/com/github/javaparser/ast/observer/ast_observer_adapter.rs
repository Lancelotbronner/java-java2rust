use crate::com::github::javaparser::ast::observer::*;
use java::lang::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;

pub struct AstObserverAdapter;

impl AstObserverAdapter {
	pub fn property_change(&self, observed_node: &Node, property: &ObservableProperty, old_value: &Object, new_value: &Object) {// do nothing
	}

	pub fn parent_change(&self, observed_node: &Node, previous_parent: &Node, new_parent: &Node) {// do nothing
	}

	pub fn list_change(&self, observed_node: &NodeList, r#type: &ListChangeType, index: i32, node_added_or_removed: &Node) {// do nothing
	}

	pub fn list_replacement(&self, observed_node: &NodeList, index: i32, old_node: &Node, new_node: &Node) {// do nothing
	}
}

impl AstObserver for AstObserverAdapter {}