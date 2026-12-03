use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;
use crate::com::github::javaparser::printer::concrete_syntax_model::ConcreteSyntaxModel;
use crate::com::github::javaparser::printer::source_printer::SourcePrinter;

pub struct CsmSingleReference {
	property: crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty,
}

impl CsmSingleReference {
	pub fn get_property(&self) -> crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty {
		return self.property;
	}

	pub fn new(property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_single_reference::CsmSingleReference {
		let mut self_ = CsmSingleReference {
			property: null,
		};

		self_.property = property;
		self_
	}

	pub fn pretty_print(&self, node: &crate::com::github::javaparser::ast::node::Node, printer: &crate::com::github::javaparser::printer::source_printer::SourcePrinter) /* thrown(java.lang.RuntimeException) */ {
		let child: Node = self.property.get_value_as_single_reference(node)?;
		if child != null {
			ConcreteSyntaxModel::generic_pretty_print(child, printer);
		}
	}

	pub fn to_string(&self) -> java::lang::String {
		return String::format("%s(property:%s)", &self.getClass().getSimpleName(), &self.get_property());
	}
}

impl crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement for CsmSingleReference {}