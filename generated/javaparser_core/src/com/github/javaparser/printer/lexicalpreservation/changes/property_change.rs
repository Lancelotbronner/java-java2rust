use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::observer::ObservableProperty;

/// The change in value of a property.
pub struct PropertyChange {
	property: ObservableProperty,
	old_value: (),
	new_value: (),
}

impl PropertyChange {
	pub fn new(property: &ObservableProperty, old_value: (), new_value: ()) -> com::github::javaparser::printer::lexicalpreservation::changes::property_change::PropertyChange {
		self.property = property;
		self.oldValue = old_value;
		self.newValue = new_value;
	}

	pub fn get_property(&self) -> ObservableProperty {
		return self.property;
	}

	pub fn get_old_value(&self) -> () {
		return self.old_value;
	}

	pub fn get_new_value(&self) -> () {
		return self.new_value;
	}

	pub fn get_value(&self, property: &ObservableProperty, node: &com::github::javaparser::ast::node::Node) -> () {
		if property == self.property {
			return self.new_value;
		}
		return property.get_raw_value(node)?;
	}
}

impl com::github::javaparser::printer::lexicalpreservation::changes::change::Change for PropertyChange {}