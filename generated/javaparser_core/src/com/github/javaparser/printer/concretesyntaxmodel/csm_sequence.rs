use crate::com::github::javaparser::printer::concretesyntaxmodel::*;
use java::lang::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::printer::source_printer::SourcePrinter;
use java::util::List;
use java::util::Objects;
use java::util::stream::Collectors;

pub struct CsmSequence {
	elements: List,
}

impl CsmSequence {
	pub fn new(elements: &List) /* thrown(java.lang.IllegalArgumentException | java.lang.NullPointerException) */ -> CsmSequence {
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

	pub fn get_elements(&self) -> List {
		return self.elements;
	}

	pub fn pretty_print(&self, node: &Node, printer: &SourcePrinter) {
		self.elements.forEach(|e| e.pretty_print(node, printer));
	}

	pub fn to_string(&self) -> String {
		return self.elements.stream().map(|e| e.toString()).collect(&Collectors::joining(",", "CsmSequence[", "]"));
	}
}

impl CsmElement for CsmSequence {}