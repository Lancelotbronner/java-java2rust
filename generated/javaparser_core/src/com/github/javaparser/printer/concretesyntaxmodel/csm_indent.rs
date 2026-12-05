use crate::com::github::javaparser::printer::concretesyntaxmodel::*;
use java::lang::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::printer::source_printer::SourcePrinter;
use crate::com::github::javaparser::printer::lexicalpreservation::text_element::TextElement;
use crate::com::github::javaparser::printer::lexicalpreservation::token_text_element::TokenTextElement;

pub struct CsmIndent;

impl CsmIndent {
	pub fn pretty_print(&self, node: &Node, printer: &SourcePrinter) /* thrown(java.lang.AssertionError) */ {
		printer.indent()?;
	}

	/*
	     * Verifies if the content of the {@code CsmElement} is the same as the provided {@code TextElement}
	     */
	pub fn is_corresponding_element(&self, text_element: &TextElement) -> bool {
		return (java::lang::instance_of::<TokenTextElement>(text_element)) && (text_element as TokenTextElement).is_space_or_tab();
	}

	pub fn hash_code(&self) -> i32 {
		return 1;
	}

	pub fn equals(&self, obj: &Object) -> bool {
		return java::lang::instance_of::<CsmIndent>(obj);
	}
}

impl CsmElement for CsmIndent {}