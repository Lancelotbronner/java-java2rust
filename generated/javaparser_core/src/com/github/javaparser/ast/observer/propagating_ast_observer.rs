use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;

/// This AstObserver attach itself to all new nodes added to the nodes already observed.
pub struct PropagatingAstObserver;

impl PropagatingAstObserver {
	/// Wrap a given observer to make it self-propagating. If the given observer is an instance of PropagatingAstObserver
	/// the observer is returned without changes.
	pub fn transform_in_propagating_observer(observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) -> crate::com::github::javaparser::ast::observer::propagating_ast_observer::PropagatingAstObserver {
		if java::lang::instance_of::<PropagatingAstObserver>(observer) {
			return observer as PropagatingAstObserver;
		}
		return Anon::new();
	}

	pub fn property_change(&self, observed_node: &crate::com::github::javaparser::ast::node::Node, property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, old_value: &java::lang::Object, new_value: &java::lang::Object) {
		self.consider_removing(old_value);
		self.consider_adding(new_value);
		self.concrete_property_change(observed_node, property, old_value, new_value);
	}

	pub fn list_change(&self, observed_node: &crate::com::github::javaparser::ast::node_list::NodeList, r#type: &crate::com::github::javaparser::ast::observer::ast_observer::ListChangeType, index: i32, node_added_or_removed: &crate::com::github::javaparser::ast::node::Node) {
		if r#type == crate::com::github::javaparser::ast::observer::ast_observer::ListChangeType::Removal {
			self.consider_removing(node_added_or_removed);
		} else if r#type == crate::com::github::javaparser::ast::observer::ast_observer::ListChangeType::Addition {
			self.consider_adding(node_added_or_removed);
		}
		self.concrete_list_change(observed_node, r#type, index, node_added_or_removed);
	}

	pub fn list_replacement(&self, observed_node: &crate::com::github::javaparser::ast::node_list::NodeList, index: i32, old_node: &crate::com::github::javaparser::ast::node::Node, new_node: &crate::com::github::javaparser::ast::node::Node) {
		if old_node == new_node {
			return;
		}
		self.consider_removing(old_node);
		self.consider_adding(new_node);
		self.concrete_list_replacement(observed_node, index, old_node, new_node);
	}

	pub fn concrete_property_change(&self, observed_node: &crate::com::github::javaparser::ast::node::Node, property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, old_value: &java::lang::Object, new_value: &java::lang::Object) {// do nothing
	}

	pub fn concrete_list_change(&self, observed_node: &crate::com::github::javaparser::ast::node_list::NodeList, r#type: &crate::com::github::javaparser::ast::observer::ast_observer::ListChangeType, index: i32, node_added_or_removed: &crate::com::github::javaparser::ast::node::Node) {// do nothing
	}

	pub fn concrete_list_replacement(&self, observed_node: &crate::com::github::javaparser::ast::node_list::NodeList, index: i32, old_value: &crate::com::github::javaparser::ast::node::Node, new_value: &crate::com::github::javaparser::ast::node::Node) {// do nothing
	}

	pub fn parent_change(&self, observed_node: &crate::com::github::javaparser::ast::node::Node, previous_parent: &crate::com::github::javaparser::ast::node::Node, new_parent: &crate::com::github::javaparser::ast::node::Node) {// do nothing
	}

	fn consider_removing(&self, element: &java::lang::Object) {
		if java::lang::instance_of::<Observable>(element) {
			if (element as Observable).is_registered(self) {
				(element as Observable).unregister(self);
			}
		}
	}

	fn consider_adding(&self, element: &java::lang::Object) /* thrown(java.lang.NoSuchFieldError | java.lang.RuntimeException) */ {
		if java::lang::instance_of::<Node>(element) {
			(element as Node).register_for_subtree(self)?;
		} else if java::lang::instance_of::<Observable>(element) {
			(element as Observable).register(self);
		}
	}
}

impl crate::com::github::javaparser::ast::observer::ast_observer::AstObserver for PropagatingAstObserver {}

struct Anon;

impl Anon {
	pub fn concrete_property_change(&self, observed_node: &crate::com::github::javaparser::ast::node::Node, property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, old_value: &java::lang::Object, new_value: &java::lang::Object) {
		observer.property_change(observed_node, property, old_value, new_value);
	}

	pub fn concrete_list_change(&self, observed_node: &crate::com::github::javaparser::ast::node_list::NodeList, r#type: &crate::com::github::javaparser::ast::observer::ast_observer::ListChangeType, index: i32, node_added_or_removed: &crate::com::github::javaparser::ast::node::Node) {
		observer.list_change(observed_node, r#type, index, node_added_or_removed);
	}

	pub fn parent_change(&self, observed_node: &crate::com::github::javaparser::ast::node::Node, previous_parent: &crate::com::github::javaparser::ast::node::Node, new_parent: &crate::com::github::javaparser::ast::node::Node) {
		observer.parent_change(observed_node, previous_parent, new_parent);
	}
}