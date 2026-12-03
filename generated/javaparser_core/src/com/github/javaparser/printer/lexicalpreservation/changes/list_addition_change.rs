use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;
use java::util::Optional;

/// The Addition of an element to a list.
pub struct ListAdditionChange {
	observable_property: crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty,
	index: i32,
	node_added: crate::com::github::javaparser::ast::node::Node,
}

impl ListAdditionChange {
	pub fn new(observable_property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, index: i32, node_added: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::printer::lexicalpreservation::changes::list_addition_change::ListAdditionChange {
		let mut self_ = ListAdditionChange {
			observable_property: null,
			index: 0,
			node_added: null,
		};

		self_.observableProperty = observable_property;
		self_.index = index;
		self_.nodeAdded = node_added;
		self_
	}

	pub fn get_value(&self, property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, node: &crate::com::github::javaparser::ast::node::Node) -> java::lang::Object {
		if property == self.observable_property {
			let mut current_raw_value: Object = NoChange::new().get_value(property, node);
			if java::lang::instance_of::<Optional>(current_raw_value) {
				let optional: Optional = current_raw_value as Optional;
				current_raw_value = optional.orElse(null);
			}
			if !(java::lang::instance_of::<NodeList>(current_raw_value)) {
				return Err(IllegalStateException::new("Expected NodeList, found " + current_raw_value.getClass().getCanonicalName()));
			}
			let current_node_list: NodeList<Node> = current_raw_value as NodeList<Node>;
			// Note: When adding to a node list children get assigned the list's parent, thus we must set the list's
			// parent before adding children (#2592).
			let new_node_list: NodeList<Node> = NodeList::new();
			new_node_list.set_parent_node(&current_node_list.get_parent_node_for_children());
			new_node_list.add_all(current_node_list);
			// Perform modification -- add to the list
			new_node_list.add(self.index, self.node_added);
			return new_node_list;
		}
		return NoChange::new().get_value(property, node);
	}

	pub fn get_property(&self) -> crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty {
		return self.observable_property;
	}
}

impl crate::com::github::javaparser::printer::lexicalpreservation::changes::change::Change for ListAdditionChange {}