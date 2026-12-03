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
	fn pretty_print(&self, node: &crate::com::github::javaparser::ast::node::Node, printer: &crate::com::github::javaparser::printer::source_printer::SourcePrinter);

	fn child(property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmSingleReference::new(property);
	}

	fn attribute(property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmAttribute::new(property);
	}

	fn sequence(elements: &[crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement]) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmSequence::new(&Arrays::asList(elements));
	}

	fn string(token_type: i32, content: &java::lang::String) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmToken::new(token_type, content);
	}

	fn string(token_type: i32) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmToken::new(token_type);
	}

	fn string_token(property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmString::new(property);
	}

	fn text_block_token(property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmString::new(property);
	}

	fn char_token(property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmChar::new(property);
	}

	fn token(token_type: i32) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmToken::new(token_type);
	}

	fn conditional(property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, condition: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_conditional::Condition, then_element: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmConditional::new(property, condition, then_element);
	}

	fn conditional(property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, condition: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_conditional::Condition, then_element: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement, else_element: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmConditional::new(property, condition, then_element, else_element);
	}

	fn conditional(properties: &java::util::List, condition: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_conditional::Condition, then_element: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement, else_element: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmConditional::new(properties, condition, then_element, else_element);
	}

	fn space() -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmToken::new(&crate::com::github::javaparser::token_types::TokenTypes::space_token_kind(), " ");
	}

	fn semicolon() -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmToken::new(GeneratedJavaParserConstants.SEMICOLON);
	}

	fn comment() -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmComment::new();
	}

	fn newline() -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement::newline(crate::com::github::javaparser::utils::line_separator::LineSeparator::System);
	}

	fn newline(line_separator: &crate::com::github::javaparser::utils::line_separator::LineSeparator) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmToken::new(&crate::com::github::javaparser::token_types::TokenTypes::eol_token_kind(line_separator)?, &line_separator.as_raw_string());
	}

	fn none() -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmNone::new();
	}

	fn comma() -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmToken::new(GeneratedJavaParserConstants.COMMA);
	}

	fn list(property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmList::new(property);
	}

	fn list(property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, separator: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmList::new(property, &CsmElement::none(), separator, CsmNone::new(), CsmNone::new());
	}

	fn list(property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, separator: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement, preceeding: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement, following: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmList::new(property, &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement::none(), separator, preceeding, following);
	}

	fn list(property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty, separator_pre: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement, separator_post: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement, preceeding: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement, following: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmList::new(property, separator_pre, separator_post, preceeding, following);
	}

	fn orphan_comments_ending() -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmOrphanCommentsEnding::new();
	}

	fn orphan_comments_before_this() -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		// FIXME
		return CsmNone::new();
	}

	fn indent() -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmIndent::new();
	}

	fn unindent() -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return CsmUnindent::new();
	}

	fn block(content: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement {
		return crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement::sequence(&crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement::token(GeneratedJavaParserConstants.LBRACE), &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement::indent(), content, &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement::unindent(), &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement::token(GeneratedJavaParserConstants.RBRACE));
	}

	/*
	     * Verifies if the content of the {@code CsmElement} is the same as the provided {@code TextElement}
	     */
	fn is_corresponding_element(&self, text_element: &crate::com::github::javaparser::printer::lexicalpreservation::text_element::TextElement) -> bool {
		return false;
	}
}