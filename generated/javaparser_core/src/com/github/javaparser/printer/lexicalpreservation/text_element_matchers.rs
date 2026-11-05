use crate::com::github::javaparser::ast::node::Node;

struct TextElementMatchers;

impl TextElementMatchers {
	fn by_token_type(token_type: i32) -> crate::com::github::javaparser::printer::lexicalpreservation::text_element_matcher::TextElementMatcher {
		return |text_element| text_element.is_token(token_type);
	}

	fn by_node(node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::printer::lexicalpreservation::text_element_matcher::TextElementMatcher {
		return |text_element| {
			return text_element.is_node(node);
		};
	}
}