use crate::com::github::javaparser::generated_java_parser_constants::GeneratedJavaParserConstants;
use crate::com::github::javaparser::range::Range;
use crate::com::github::javaparser::ast::node::Node;
use java::util::Optional;

pub struct TextElement;

impl TextElement {
	fn expand(&self) -> java::lang::String {}

	fn is_token(&self, token_kind: i32) -> bool {}

	fn is_comment_token(&self) -> bool {
		return self.is_token(GeneratedJavaParserConstants.JAVADOC_COMMENT) || self.is_token(GeneratedJavaParserConstants.SINGLE_LINE_COMMENT) || self.is_token(GeneratedJavaParserConstants.MULTI_LINE_COMMENT);
	}

	pub fn r#match(&self, text_element: &crate::com::github::javaparser::printer::lexicalpreservation::text_element::TextElement) -> bool {
		return self.equals(text_element);
	}

	fn is_node(&self, node: &crate::com::github::javaparser::ast::node::Node) -> bool {}

	pub fn is_literal(&self) -> bool {}

	pub fn is_white_space(&self) -> bool {}

	pub fn is_space_or_tab(&self) -> bool {}

	pub fn is_newline(&self) -> bool {}

	pub fn is_comment(&self) -> bool {}

	pub fn is_separator(&self) -> bool {}

	pub fn is_identifier(&self) -> bool {}

	pub fn is_keyword(&self) -> bool {}

	pub fn is_primitive(&self) -> bool {}

	pub fn is_white_space_or_comment(&self) -> bool {
		return self.is_white_space() || self.is_comment();
	}

	/// Is this TextElement representing a child of the given class?
	pub fn is_child_of_class(&self, node_class: &java::lang::Class) -> bool {}

	pub fn is_child(&self) -> bool {
		return self.is_child_of_class(java::lang::class_of::<Node>());
	}

	fn get_range(&self) -> java::util::Optional {}

	/// Creates a {@link TextElementMatcher} that matches any TextElement with the same range as this TextElement.<br>
	/// This can be used to curry another TextElementMatcher.<br>
	/// e.g. {@code someTextElementMatcher.and(textElement.matchByRange());}
	/// @return TextElementMatcher that matches any TextElement with the same Range
	fn match_by_range(&self) -> crate::com::github::javaparser::printer::lexicalpreservation::text_element_matcher::TextElementMatcher {
		return |// harsh on that:
		text_element: &TextElement| self.get_range().flatMap(|r1| text_element.get_range().map(r1::equals)).or_else(true);
	}
}

impl crate::com::github::javaparser::printer::lexicalpreservation::text_element_matcher::TextElementMatcher for TextElement {}

impl crate::com::github::javaparser::printer::lexicalpreservation::printable_text_element::PrintableTextElement for TextElement {}