use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;
use crate::com::github::javaparser::printer::source_printer::SourcePrinter;

pub struct CsmString {
	property: crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty,
}

impl CsmString {
	pub fn new(property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_string::CsmString {
		let mut self_ = CsmString {
			property: null,
		};

		self_.property = property;
		self_
	}

	pub fn get_property(&self) -> crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty {
		return self.property;
	}

	pub fn pretty_print(&self, node: &crate::com::github::javaparser::ast::node::Node, printer: &crate::com::github::javaparser::printer::source_printer::SourcePrinter) /* thrown(java.lang.RuntimeException) */ {
		printer.print("\"");
		printer.print(&self.property.get_value_as_string_attribute(node)?);
		printer.print("\"");
	}

	pub fn to_string(&self) -> java::lang::String {
		return String::format("%s(property:%s)", &self.getClass().getSimpleName(), &self.get_property());
	}
}

impl crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement for CsmString {}