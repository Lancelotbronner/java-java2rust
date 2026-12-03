use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;

pub struct AstObserverAdapter;

impl AstObserverAdapter {
	pub fn property_change(&self, observed_node: &crate::com::github::javaparser::ast::node::Node, property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, old_value: &java::lang::Object, new_value: &java::lang::Object) {// do nothing
	}

	pub fn parent_change(&self, observed_node: &crate::com::github::javaparser::ast::node::Node, previous_parent: &crate::com::github::javaparser::ast::node::Node, new_parent: &crate::com::github::javaparser::ast::node::Node) {// do nothing
	}

	pub fn list_change(&self, observed_node: &crate::com::github::javaparser::ast::node_list::NodeList, r#type: &crate::com::github::javaparser::ast::observer::ast_observer::ListChangeType, index: i32, node_added_or_removed: &crate::com::github::javaparser::ast::node::Node) {// do nothing
	}

	pub fn list_replacement(&self, observed_node: &crate::com::github::javaparser::ast::node_list::NodeList, index: i32, old_node: &crate::com::github::javaparser::ast::node::Node, new_node: &crate::com::github::javaparser::ast::node::Node) {// do nothing
	}
}

impl crate::com::github::javaparser::ast::observer::ast_observer::AstObserver for AstObserverAdapter {}