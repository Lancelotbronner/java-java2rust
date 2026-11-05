use crate::com::github::javaparser::java_token::JavaToken;
use crate::com::github::javaparser::java_token::Kind;
use crate::com::github::javaparser::range::Range;
use crate::com::github::javaparser::ast::node::Node;
use java::util::Optional;

pub trait TokenTextElement: crate::com::github::javaparser::printer::lexicalpreservation::text_element::TextElement {
	// Visible for testing
	fn get_text(&self) -> java::lang::String;
	fn get_token_kind(&self) -> i32;
	fn get_token(&self) -> crate::com::github::javaparser::java_token::JavaToken;
	fn equals(&self, o: &java::lang::Object) -> bool;
	fn hash_code(&self) -> i32;
	fn to_string(&self) -> java::lang::String;
	fn accept(&self, visitor: &crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_visitor::LexicalPreservingVisitor);
}

pub struct TokenTextElement {
	base: crate::com::github::javaparser::printer::lexicalpreservation::text_element::TextElement,
	token: crate::com::github::javaparser::java_token::JavaToken,
}

impl crate::com::github::javaparser::printer::lexicalpreservation::text_element::TextElement for TokenTextElement {
	fn expand(&self) -> java::lang::String { self.token.get_text() }
	fn is_token(&self, token_kind: i32) -> bool { self.token.get_kind() == token_kind }
	fn is_comment_token(&self) -> bool { self.is_token(GeneratedJavaParserConstants.JAVADOC_COMMENT) || self.is_token(GeneratedJavaParserConstants.SINGLE_LINE_COMMENT) || self.is_token(GeneratedJavaParserConstants.MULTI_LINE_COMMENT) }
	fn r#match(&self, text_element: &crate::com::github::javaparser::printer::lexicalpreservation::text_element::TextElement) -> bool { self.equals(text_element) }
	fn is_node(&self, node: &crate::com::github::javaparser::ast::node::Node) -> bool { false }
	fn is_literal(&self) -> bool { self.get_token().get_category()?.is_literal() }
	fn is_white_space(&self) -> bool { self.token.get_category()?.is_whitespace() }
	fn is_space_or_tab(&self) -> bool { self.token.get_category()?.is_whitespace_but_not_end_of_line() }
	fn is_newline(&self) -> bool { self.token.get_category()?.is_end_of_line() }
	fn is_comment(&self) -> bool { self.token.get_category()?.is_comment() }
	fn is_separator(&self) -> bool { self.token.get_category()?.is_separator() }
	fn is_identifier(&self) -> bool { self.get_token().get_category()?.is_identifier() }
	fn is_keyword(&self) -> bool { self.get_token().get_category()?.is_keyword() }
	fn is_primitive(&self) -> bool { Kind::value_of(&self.get_token_kind())?.is_primitive() }
	fn is_white_space_or_comment(&self) -> bool { self.is_white_space() || self.is_comment() }
	fn is_child_of_class(&self, node_class: &java::lang::Class) -> bool { false }
	fn is_child(&self) -> bool { self.is_child_of_class(java::lang::class_of::<Node>()) }
	fn get_range(&self) -> java::util::Optional { self.token.get_range() }
	/// Creates a {@link TextElementMatcher} that matches any TextElement with the same range as this TextElement.<br>
	/// This can be used to curry another TextElementMatcher.<br>
	/// e.g. {@code someTextElementMatcher.and(textElement.matchByRange());}
	/// @return TextElementMatcher that matches any TextElement with the same Range
	fn match_by_range(&self) -> crate::com::github::javaparser::printer::lexicalpreservation::text_element_matcher::TextElementMatcher { |// harsh on that:
	text_element: &TextElement| self.get_range().flatMap(|r1| text_element.get_range().map(r1::equals)).or_else(true) }
}

impl crate::com::github::javaparser::printer::lexicalpreservation::token_text_element::TokenTextElement for TokenTextElement {
	// Visible for testing
	fn get_text(&self) -> java::lang::String { self.token.get_text() }
	fn get_token_kind(&self) -> i32 { self.token.get_kind() }
	fn get_token(&self) -> crate::com::github::javaparser::java_token::JavaToken { self.token }
	fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: TokenTextElement = o as TokenTextElement;
		return self.token.equals(that.token);
	}
	fn hash_code(&self) -> i32 { self.token.hash_code() }
	fn to_string(&self) -> java::lang::String { self.token.to_string() }
	fn accept(&self, visitor: &crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_visitor::LexicalPreservingVisitor) { visitor.visit(self) }
}

impl TokenTextElement {
	fn new(token: &crate::com::github::javaparser::java_token::JavaToken) -> crate::com::github::javaparser::printer::lexicalpreservation::token_text_element::TokenTextElement {
		let mut self_ = TokenTextElement {
			base: crate::com::github::javaparser::printer::lexicalpreservation::text_element::TextElement::new(),
			token: null,
		};

		self_.token = token;
		self_
	}

	fn new(token_kind: i32, text: &java::lang::String) -> crate::com::github::javaparser::printer::lexicalpreservation::token_text_element::TokenTextElement {
		let mut self_ = TokenTextElement::new(JavaToken::new(token_kind, text));
		self_
	}

	fn new(token_kind: i32) -> crate::com::github::javaparser::printer::lexicalpreservation::token_text_element::TokenTextElement {
		let mut self_ = TokenTextElement::new(JavaToken::new(token_kind));
		self_
	}
}

impl crate::com::github::javaparser::printer::lexicalpreservation::text_element_matcher::TextElementMatcher for TokenTextElement {}

impl crate::com::github::javaparser::printer::lexicalpreservation::printable_text_element::PrintableTextElement for TokenTextElement {}