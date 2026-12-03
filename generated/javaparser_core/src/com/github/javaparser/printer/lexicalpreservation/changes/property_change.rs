use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;

/// The change in value of a property.
pub struct PropertyChange {
	property: crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty,
	old_value: java::lang::Object,
	new_value: java::lang::Object,
}

impl PropertyChange {
	pub fn new(property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, old_value: &java::lang::Object, new_value: &java::lang::Object) -> crate::com::github::javaparser::printer::lexicalpreservation::changes::property_change::PropertyChange {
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

	pub fn get_property(&self) -> crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty {
		return self.property;
	}

	pub fn get_old_value(&self) -> java::lang::Object {
		return self.old_value;
	}

	pub fn get_new_value(&self) -> java::lang::Object {
		return self.new_value;
	}

	pub fn get_value(&self, property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, node: &crate::com::github::javaparser::ast::node::Node) -> java::lang::Object {
		if property == self.property {
			return self.new_value;
		}
		return property.get_raw_value(node)?;
	}
}

impl crate::com::github::javaparser::printer::lexicalpreservation::changes::change::Change for PropertyChange {}