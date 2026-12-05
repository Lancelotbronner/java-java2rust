use crate::com::github::javaparser::printer::concretesyntaxmodel::*;
use java::lang::*;
use crate::com::github::javaparser::token_types::TokenTypes::eolTokenKind;
use crate::com::github::javaparser::token_types::TokenTypes::spaceTokenKind;
use crate::com::github::javaparser::generated_java_parser_constants::GeneratedJavaParserConstants;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;
use crate::com::github::javaparser::printer::source_printer::SourcePrinter;
use crate::com::github::javaparser::printer::lexicalpreservation::text_element::TextElement;
use crate::com::github::javaparser::utils::line_separator::LineSeparator;
use java::util::Arrays;
use java::util::List;

pub trait CsmElement {
	fn pretty_print(&self, node: &Node, printer: &SourcePrinter);

	fn child(property: &ObservableProperty) -> CsmElement {
		return CsmSingleReference::new(property);
	}

	fn attribute(property: &ObservableProperty) -> CsmElement {
		return CsmAttribute::new(property);
	}

	fn sequence(elements: &[CsmElement]) -> CsmElement {
		return CsmSequence::new(&Arrays::asList(elements));
	}

	fn string(token_type: i32, content: &String) -> CsmElement {
		return CsmToken::new(token_type, content);
	}

	fn string(token_type: i32) -> CsmElement {
		return CsmToken::new(token_type);
	}

	fn string_token(property: &ObservableProperty) -> CsmElement {
		return CsmString::new(property);
	}

	fn text_block_token(property: &ObservableProperty) -> CsmElement {
		return CsmString::new(property);
	}

	fn char_token(property: &ObservableProperty) -> CsmElement {
		return CsmChar::new(property);
	}

	fn token(token_type: i32) -> CsmElement {
		return CsmToken::new(token_type);
	}

	fn conditional(property: &ObservableProperty, condition: &Condition, then_element: &CsmElement) -> CsmElement {
		return CsmConditional::new(property, condition, then_element);
	}

	fn conditional(property: &ObservableProperty, condition: &Condition, then_element: &CsmElement, else_element: &CsmElement) -> CsmElement {
		return CsmConditional::new(property, condition, then_element, else_element);
	}

	fn conditional(properties: &List, condition: &Condition, then_element: &CsmElement, else_element: &CsmElement) -> CsmElement {
		return CsmConditional::new(properties, condition, then_element, else_element);
	}

	fn space() -> CsmElement {
		return CsmToken::new(&crate::com::github::javaparser::token_types::TokenTypes::space_token_kind(), " ");
	}

	fn semicolon() -> CsmElement {
		return CsmToken::new(GeneratedJavaParserConstants.SEMICOLON);
	}

	fn comment() -> CsmElement {
		return CsmComment::new();
	}

	fn newline() -> CsmElement {
		return CsmElement::newline(crate::com::github::javaparser::utils::line_separator::LineSeparator::System);
	}

	fn newline(line_separator: &LineSeparator) -> CsmElement {
		return CsmToken::new(&crate::com::github::javaparser::token_types::TokenTypes::eol_token_kind(line_separator)?, &line_separator.as_raw_string());
	}

	fn none() -> CsmElement {
		return CsmNone::new();
	}

	fn comma() -> CsmElement {
		return CsmToken::new(GeneratedJavaParserConstants.COMMA);
	}

	fn list(property: &ObservableProperty) -> CsmElement {
		return CsmList::new(property);
	}

	fn list(property: &ObservableProperty, separator: &CsmElement) -> CsmElement {
		return CsmList::new(property, &CsmElement::none(), separator, CsmNone::new(), CsmNone::new());
	}

	fn list(property: &ObservableProperty, separator: &CsmElement, preceeding: &CsmElement, following: &CsmElement) -> CsmElement {
		return CsmList::new(property, &CsmElement::none(), separator, preceeding, following);
	}

	fn list(property: &ObservableProperty, separator_pre: &CsmElement, separator_post: &CsmElement, preceeding: &CsmElement, following: &CsmElement) -> CsmElement {
		return CsmList::new(property, separator_pre, separator_post, preceeding, following);
	}

	fn orphan_comments_ending() -> CsmElement {
		return CsmOrphanCommentsEnding::new();
	}

	fn orphan_comments_before_this() -> CsmElement {
		// FIXME
		return CsmNone::new();
	}

	fn indent() -> CsmElement {
		return CsmIndent::new();
	}

	fn unindent() -> CsmElement {
		return CsmUnindent::new();
	}

	fn block(content: &CsmElement) -> CsmElement {
		return CsmElement::sequence(&CsmElement::token(GeneratedJavaParserConstants.LBRACE), &CsmElement::indent(), content, &CsmElement::unindent(), &CsmElement::token(GeneratedJavaParserConstants.RBRACE));
	}

	/*
	     * Verifies if the content of the {@code CsmElement} is the same as the provided {@code TextElement}
	     */
	fn is_corresponding_element(&self, text_element: &TextElement) -> bool {
		return false;
	}
}