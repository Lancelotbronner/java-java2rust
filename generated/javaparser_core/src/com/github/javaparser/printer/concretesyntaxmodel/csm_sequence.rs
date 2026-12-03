use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::printer::source_printer::SourcePrinter;
use java::util::List;
use java::util::Objects;
use java::util::stream::Collectors;

pub struct CsmSequence {
	elements: java::util::List,
}

impl CsmSequence {
	pub fn new(elements: &java::util::List) /* thrown(java.lang.IllegalArgumentException | java.lang.NullPointerException) */ -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_sequence::CsmSequence {
		let mut self_ = CsmSequence {
			elements: null,
		};

		if elements == null {
			return Err(NullPointerException::new());
		}
		if elements.stream().anyMatch(Objects::isNull) {
			return Err(IllegalArgumentException::new("Null element in the sequence"));
		}
		self_.elements = elements;
		self_
	}

	pub fn get_elements(&self) -> java::util::List {
		return self.elements;
	}

	pub fn pretty_print(&self, node: &crate::com::github::javaparser::ast::node::Node, printer: &crate::com::github::javaparser::printer::source_printer::SourcePrinter) {
		self.elements.forEach(|e| e.pretty_print(node, printer));
	}

	pub fn to_string(&self) -> java::lang::String {
		return self.elements.stream().map(|e| e.toString()).collect(&Collectors::joining(",", "CsmSequence[", "]"));
	}
}

impl crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement for CsmSequence {}