use crate::com::github::javaparser::printer::lexicalpreservation::changes::*;
use java::lang::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;

/// No change. The Node is not mutated.
pub struct NoChange;

impl NoChange {
	pub fn get_value(&self, property: &ObservableProperty, node: &Node) -> Object {
		return property.get_raw_value(node)?;
	}

	pub fn get_property(&self) -> ObservableProperty {
		unimplemented!();
	}
}

impl Change for NoChange {}