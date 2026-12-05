use crate::com::github::javaparser::printer::concretesyntaxmodel::*;
use java::lang::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::printer::source_printer::SourcePrinter;

pub struct CsmUnindent;

impl CsmUnindent {
	pub fn pretty_print(&self, node: &Node, printer: &SourcePrinter) /* thrown(java.lang.IllegalStateException) */ {
		printer.unindent()?;
	}

	pub fn hash_code(&self) -> i32 {
		return 2;
	}

	pub fn equals(&self, obj: &Object) -> bool {
		return java::lang::instance_of::<CsmUnindent>(obj);
	}
}

impl CsmElement for CsmUnindent {}