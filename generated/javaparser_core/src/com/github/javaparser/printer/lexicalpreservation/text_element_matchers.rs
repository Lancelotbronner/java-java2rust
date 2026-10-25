use crate::com::github::javaparser::ast::Node;

struct TextElementMatchers;

impl TextElementMatchers {
	fn by_token_type(token_type: i32) -> com::github::javaparser::printer::lexicalpreservation::text_element_matcher::TextElementMatcher {
		return |text_element| text_element.is_token(token_type);
	}

	fn by_node(node: &com::github::javaparser::ast::node::Node) -> com::github::javaparser::printer::lexicalpreservation::text_element_matcher::TextElementMatcher {
		return |text_element| {
			return text_element.is_node(node);
		};
	}
}