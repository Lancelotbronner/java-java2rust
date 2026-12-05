use crate::com::github::javaparser::printer::lexicalpreservation::*;
use java::lang::*;
use crate::com::github::javaparser::range::Range;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::comments::comment::Comment;
use java::util::Optional;

/// Represent the position of a child node in the NodeText of its parent.
pub trait ChildTextElement: TextElement {
	fn get_child(&self) -> Node;
	fn get_node_text_for_wrapped_node(&self) -> NodeText;
	fn equals(&self, o: &Object) -> bool;
	fn hash_code(&self) -> i32;
	fn to_string(&self) -> String;
	fn accept(&self, visitor: &LexicalPreservingVisitor);
}

pub struct ChildTextElement {
	base: TextElement,
	child: Node,
}

impl TextElement for ChildTextElement {
	fn expand(&self) -> String { LexicalPreservingPrinter::print(self.child) }
	fn is_token(&self, token_kind: i32) -> bool { false }
	fn is_comment_token(&self) -> bool { self.is_token(GeneratedJavaParserConstants.JAVADOC_COMMENT) || self.is_token(GeneratedJavaParserConstants.SINGLE_LINE_COMMENT) || self.is_token(GeneratedJavaParserConstants.MULTI_LINE_COMMENT) }
	fn r#match(&self, text_element: &TextElement) -> bool { self.equals(text_element) }
	fn is_node(&self, node: &Node) -> bool { node == self.child }
	fn is_literal(&self) -> bool { false }
	fn is_white_space(&self) -> bool { false }
	fn is_space_or_tab(&self) -> bool { false }
	fn is_newline(&self) -> bool { false }
	fn is_comment(&self) -> bool { java::lang::instance_of::<Comment>(self.child) }
	fn is_separator(&self) -> bool { false }
	fn is_identifier(&self) -> bool { false }
	fn is_keyword(&self) -> bool { false }
	fn is_primitive(&self) -> bool { false }
	fn is_white_space_or_comment(&self) -> bool { self.is_white_space() || self.is_comment() }
	fn is_child_of_class(&self, node_class: &Class) -> bool { node_class.isInstance(self.child) }
	fn is_child(&self) -> bool { self.is_child_of_class(java::lang::class_of::<Node>()) }
	fn get_range(&self) -> Optional { self.child.get_range() }
	/// Creates a {@link TextElementMatcher} that matches any TextElement with the same range as this TextElement.<br>
	/// This can be used to curry another TextElementMatcher.<br>
	/// e.g. {@code someTextElementMatcher.and(textElement.matchByRange());}
	/// @return TextElementMatcher that matches any TextElement with the same Range
	fn match_by_range(&self) -> TextElementMatcher { |// harsh on that:
	text_element: &TextElement| self.get_range().flatMap(|r1| text_element.get_range().map(r1::equals)).or_else(true) }
}

impl ChildTextElement for ChildTextElement {
	fn get_child(&self) -> Node { self.child }
	fn get_node_text_for_wrapped_node(&self) -> NodeText { LexicalPreservingPrinter::get_or_create_node_text(self.child) }
	fn equals(&self, o: &Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: ChildTextElement = o as ChildTextElement;
		return self.child.equals(that.child);
	}
	fn hash_code(&self) -> i32 { self.child.hash_code() }
	fn to_string(&self) -> String { "ChildTextElement{" + self.child + '}' }
	fn accept(&self, visitor: &LexicalPreservingVisitor) {
		let node_text: NodeText = self.get_node_text_for_wrapped_node();
		node_text.get_elements().forEach(|element| element.accept(visitor));
	}
}

impl ChildTextElement {
	fn new(child: &Node) -> ChildTextElement {
		let mut self_ = ChildTextElement {
			base: TextElement::new(),
			child: null,
		};

		self_.child = child;
		self_
	}
}

impl TextElementMatcher for ChildTextElement {}

impl PrintableTextElement for ChildTextElement {}