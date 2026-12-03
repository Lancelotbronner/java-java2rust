use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;

/// No change. The Node is not mutated.
pub struct NoChange;

impl NoChange {
	pub fn get_value(&self, property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, node: &crate::com::github::javaparser::ast::node::Node) -> java::lang::Object {
		return property.get_raw_value(node)?;
	}

	pub fn get_property(&self) -> crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty {
		unimplemented!();
	}
}

impl crate::com::github::javaparser::printer::lexicalpreservation::changes::change::Change for NoChange {}