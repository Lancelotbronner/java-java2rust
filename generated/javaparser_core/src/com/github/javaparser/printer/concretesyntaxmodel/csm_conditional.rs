use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;
use crate::com::github::javaparser::printer::source_printer::SourcePrinter;
use java::util::Arrays;
use java::util::List;

pub struct CsmConditional {
	condition: crate::com::github::javaparser::printer::concretesyntaxmodel::csm_conditional::Condition,
	properties: java::util::List,
	then_element: crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement,
	else_element: crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement,
}

impl CsmConditional {
	pub fn get_condition(&self) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_conditional::Condition {
		return self.condition;
	}

	pub fn get_property(&self) -> crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty {
		if self.properties.size() > 1 {
			return Err(IllegalStateException::new());
		}
		return self.properties.get(0);
	}

	pub fn get_properties(&self) -> java::util::List {
		return self.properties;
	}

	pub fn get_then_element(&self) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return self.then_element;
	}

	pub fn get_else_element(&self) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return self.else_element;
	}

	pub fn new(property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, condition: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_conditional::Condition, then_element: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement, else_element: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_conditional::CsmConditional {
		let mut self_ = CsmConditional {
			condition: null,
			properties: null,
			then_element: null,
			else_element: null,
		};

		self_.properties = Arrays::asList(property);
		self_.condition = condition;
		self_.thenElement = then_element;
		self_.elseElement = else_element;
		self_
	}

	pub fn new(properties: &java::util::List, condition: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_conditional::Condition, then_element: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement, else_element: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) /* thrown(java.lang.IllegalArgumentException) */ -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_conditional::CsmConditional {
		let mut self_ = CsmConditional {
			condition: null,
			properties: null,
			then_element: null,
			else_element: null,
		};

		if properties.size() < 1 {
			return Err(IllegalArgumentException::new());
		}
		self_.properties = properties;
		self_.condition = condition;
		self_.thenElement = then_element;
		self_.elseElement = else_element;
		self_
	}

	pub fn new(property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, condition: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_conditional::Condition, then_element: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_conditional::CsmConditional {
		let mut self_ = CsmConditional::new(property, condition, then_element, CsmNone::new());
		self_
	}

	pub fn pretty_print(&self, node: &crate::com::github::javaparser::ast::node::Node, printer: &crate::com::github::javaparser::printer::source_printer::SourcePrinter) {
		let mut test: bool = false;
		for prop in self.properties {
			test = test || self.condition.evaluate(node, prop);
		}
		if test {
			self.then_element.pretty_print(node, printer);
		} else {
			self.else_element.pretty_print(node, printer);
		}
	}
}

impl crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement for CsmConditional {}

pub enum Condition {
	IsEmpty,
	IsNotEmpty,
	IsPresent,
	Flag
}