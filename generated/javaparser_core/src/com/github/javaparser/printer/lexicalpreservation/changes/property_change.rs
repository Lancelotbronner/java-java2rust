use crate::com::github::javaparser::printer::lexicalpreservation::changes::*;
use java::lang::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;

/// The change in value of a property.
pub struct PropertyChange {
	property: ObservableProperty,
	old_value: Object,
	new_value: Object,
}

impl PropertyChange {
	pub fn new(property: &ObservableProperty, old_value: &Object, new_value: &Object) -> PropertyChange {
		let mut self_ = PropertyChange {
			property: null,
			old_value: null,
			new_value: null,
		};

		self_.property = property;
		self_.oldValue = old_value;
		self_.newValue = new_value;
		self_
	}

	pub fn get_property(&self) -> ObservableProperty {
		return self.property;
	}

	pub fn get_old_value(&self) -> Object {
		return self.old_value;
	}

	pub fn get_new_value(&self) -> Object {
		return self.new_value;
	}

	pub fn get_value(&self, property: &ObservableProperty, node: &Node) -> Object {
		if property == self.property {
			return self.new_value;
		}
		return property.get_raw_value(node)?;
	}
}

impl Change for PropertyChange {}