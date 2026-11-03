use crate::com::github::javaparser::TokenTypes::eolTokenKind;
use crate::com::github::javaparser::TokenTypes::spaceTokenKind;
use crate::com::github::javaparser::GeneratedJavaParserConstants;
use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::observer::ObservableProperty;
use crate::com::github::javaparser::printer::SourcePrinter;
use crate::com::github::javaparser::printer::lexicalpreservation::TextElement;
use crate::com::github::javaparser::utils::LineSeparator;
use java::util::Arrays;
use java::util::List;

pub trait CsmElement {
	fn pretty_print(&self, node: &com::github::javaparser::ast::node::Node, printer: &com::github::javaparser::printer::source_printer::SourcePrinter);

	fn child(property: &ObservableProperty) -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmSingleReference::new(property);
	}

	fn attribute(property: &ObservableProperty) -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmAttribute::new(property);
	}

	fn sequence(elements: &[com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement]) -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmSequence::new(&Arrays::asList(elements));
	}

	fn string(token_type: i32, content: &java::lang::String) -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmToken::new(token_type, content);
	}

	fn string(token_type: i32) -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmToken::new(token_type);
	}

	fn string_token(property: &ObservableProperty) -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmString::new(property);
	}

	fn text_block_token(property: &ObservableProperty) -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmString::new(property);
	}

	fn char_token(property: &ObservableProperty) -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmChar::new(property);
	}

	fn token(token_type: i32) -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmToken::new(token_type);
	}

	fn conditional(property: &ObservableProperty, condition: &Condition, then_element: &com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmConditional::new(property, condition, then_element);
	}

	fn conditional(property: &ObservableProperty, condition: &Condition, then_element: &com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement, else_element: &com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmConditional::new(property, condition, then_element, else_element);
	}

	fn conditional(properties: &java::util::List, condition: &Condition, then_element: &com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement, else_element: &com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmConditional::new(properties, condition, then_element, else_element);
	}

	fn space() -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmToken::new(&com::github::javaparser::token_types::TokenTypes::space_token_kind(), " ");
	}

	fn semicolon() -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmToken::new(GeneratedJavaParserConstants.SEMICOLON);
	}

	fn comment() -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmComment::new();
	}

	fn newline() -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement::newline(LineSeparator::SYSTEM);
	}

	fn newline(line_separator: &LineSeparator) -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmToken::new(&com::github::javaparser::token_types::TokenTypes::eol_token_kind(line_separator)?, &line_separator.as_raw_string());
	}

	fn none() -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmNone::new();
	}

	fn comma() -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmToken::new(GeneratedJavaParserConstants.COMMA);
	}

	fn list(property: &ObservableProperty) -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmList::new(property);
	}

	fn list(property: &ObservableProperty, separator: &com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmList::new(property, &CsmElement::none(), separator, CsmNone::new(), CsmNone::new());
	}

	fn list(property: &ObservableProperty, separator: &com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement, preceeding: &com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement, following: &com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmList::new(property, &com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement::none(), separator, preceeding, following);
	}

	fn list(property: &ObservableProperty, separator_pre: &com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement, separator_post: &com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement, preceeding: &com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement, following: &com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmList::new(property, separator_pre, separator_post, preceeding, following);
	}

	fn orphan_comments_ending() -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmOrphanCommentsEnding::new();
	}

	fn orphan_comments_before_this() -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		// FIXME
		return CsmNone::new();
	}

	fn indent() -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmIndent::new();
	}

	fn unindent() -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmUnindent::new();
	}

	fn block(content: &com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement::sequence(&com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement::token(GeneratedJavaParserConstants.LBRACE), &com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement::indent(), content, &com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement::unindent(), &com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement::token(GeneratedJavaParserConstants.RBRACE));
	}

	/*
	     * Verifies if the content of the {@code CsmElement} is the same as the provided {@code TextElement}
	     */
	fn is_corresponding_element(&self, text_element: &com::github::javaparser::printer::lexicalpreservation::text_element::TextElement) -> bool {
		return false;
	}
}