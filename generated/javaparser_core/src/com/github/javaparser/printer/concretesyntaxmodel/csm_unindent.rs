use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::printer::source_printer::SourcePrinter;

pub struct CsmUnindent;

impl CsmUnindent {
	pub fn pretty_print(&self, node: &crate::com::github::javaparser::ast::node::Node, printer: &crate::com::github::javaparser::printer::source_printer::SourcePrinter) /* thrown(java.lang.IllegalStateException) */ {
		printer.unindent()?;
	}

	pub fn hash_code(&self) -> i32 {
		return 2;
	}

	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		return java::lang::instance_of::<CsmUnindent>(obj);
	}
}

impl crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement for CsmUnindent {}