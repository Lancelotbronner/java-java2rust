use crate::com::github::javaparser::ast::node::Node;
use java::util::Collection;
use java::util::LinkedList;
use java::util::List;

/// This contains the lexical information for a single node.
/// It is basically a list of tokens and children.
/// <p>This class has been refactored to use {@link TextElementList} internally
/// for better code reuse and maintainability, while preserving the exact same
/// external API and behavior.
struct NodeText {
	elements: crate::com::github::javaparser::printer::lexicalpreservation::text_element_list::TextElementList,
}

impl NodeText {
	pub const NOT_FOUND: i32 = -1;

	fn new(elements: &java::util::List) -> crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText {
		let mut self_ = NodeText {
			elements: null,
		};

		self_.elements = TextElementList::new(elements);
		self_
	}

	fn new() -> crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText {
		let mut self_ = NodeText::new(LinkedList::new());
		self_
	}

	//
	// Constructors
	//
	//
	// Adding elements
	//
	/// Add an element at the end.
	fn add_element(&self, node_text_element: &crate::com::github::javaparser::printer::lexicalpreservation::text_element::TextElement) {
		self.elements.insert(&self.elements.size(), node_text_element);
	}

	/// Add an element at the given position.
	fn add_element(&self, index: i32, node_text_element: &crate::com::github::javaparser::printer::lexicalpreservation::text_element::TextElement) {
		self.elements.insert(index, node_text_element);
	}

	fn add_child(&self, child: &crate::com::github::javaparser::ast::node::Node) {
		self.add_element(ChildTextElement::new(child));
	}

	fn add_child(&self, index: i32, child: &crate::com::github::javaparser::ast::node::Node) {
		self.add_element(index, ChildTextElement::new(child));
	}

	fn add_token(&self, token_kind: i32, text: &java::lang::String) {
		self.add_element(TokenTextElement::new(token_kind, text));
	}

	fn add_token(&self, index: i32, token_kind: i32, text: &java::lang::String) {
		self.add_element(index, TokenTextElement::new(token_kind, text));
	}

	//
	// Finding elements
	//
	/// Finds the first element matching the given matcher.
	/// @param matcher the matcher to use
	/// @return the index of the first matching element
	/// @throws IllegalArgumentException if no matching element is found
	fn find_element(&self, matcher: &crate::com::github::javaparser::printer::lexicalpreservation::text_element_matcher::TextElementMatcher) -> i32 {
		return self.find_element(matcher, 0)?;
	}

	/// Finds the first element matching the given matcher, starting from the given index.
	/// @param matcher the matcher to use
	/// @param from the starting index (inclusive)
	/// @return the index of the first matching element
	/// @throws IllegalArgumentException if no matching element is found
	fn find_element(&self, matcher: &crate::com::github::javaparser::printer::lexicalpreservation::text_element_matcher::TextElementMatcher, from: i32) -> i32 {
		let res: i32 = self.try_to_find_element(matcher, from);
		if res == crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText::NOT_FOUND {
			return Err(IllegalArgumentException::new(&String::format("I could not find child '%s' from position %d. Elements: %s", matcher, from, &self.elements.to_list())));
		}
		return res;
	}

	/// Tries to find an element matching the given matcher, starting from the given index.
	/// Returns NOT_FOUND if no matching element is found.
	/// @param matcher the matcher to use
	/// @param from the starting index (inclusive)
	/// @return the index of the first matching element, or NOT_FOUND
	fn try_to_find_element(&self, matcher: &crate::com::github::javaparser::printer::lexicalpreservation::text_element_matcher::TextElementMatcher, from: i32) -> i32 {
		return self.elements.find_next(from, matcher::match);
	}

	/// Finds the first occurrence of the given child node.
	/// @param child the child to find
	/// @return the index of the child
	/// @throws IllegalArgumentException if child is not found
	fn find_child(&self, child: &crate::com::github::javaparser::ast::node::Node) -> i32 {
		return self.find_child(child, 0);
	}

	/// Finds the first occurrence of the given child node, starting from the given index.
	/// @param child the child to find
	/// @param from the starting index (inclusive)
	/// @return the index of the child
	/// @throws IllegalArgumentException if child is not found
	fn find_child(&self, child: &crate::com::github::javaparser::ast::node::Node, from: i32) -> i32 {
		return self.find_element(&TextElementMatchers::by_node(child), from)?;
	}

	/// Tries to find the first occurrence of the given child node.
	/// @param child the child to find
	/// @return the index of the child, or NOT_FOUND
	fn try_to_find_child(&self, child: &crate::com::github::javaparser::ast::node::Node) -> i32 {
		return self.try_to_find_child(child, 0);
	}

	/// Tries to find the first occurrence of the given child node, starting from the given index.
	/// @param child the child to find
	/// @param from the starting index (inclusive)
	/// @return the index of the child, or NOT_FOUND
	fn try_to_find_child(&self, child: &crate::com::github::javaparser::ast::node::Node, from: i32) -> i32 {
		return self.try_to_find_element(&TextElementMatchers::by_node(child), from);
	}

	//
	// Removing single elements
	//
	/// Removes the first element matching the given matcher.
	/// Optionally removes following whitespace.
	/// @param matcher the matcher to use
	/// @param potentiallyFollowingWhitespace if true, removes following whitespace element
	/// @throws IllegalArgumentException if no matching element is found
	/// @throws UnsupportedOperationException if whitespace removal is requested but no element follows
	pub fn remove(&self, matcher: &crate::com::github::javaparser::printer::lexicalpreservation::text_element_matcher::TextElementMatcher, potentially_following_whitespace: bool) /* thrown(java.lang.IllegalArgumentException | java.lang.UnsupportedOperationException) */ {
		// Find the matching element using our optimized search
		let index: i32 = self.try_to_find_element(matcher, 0);
		if index == crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText::NOT_FOUND {
			return Err(IllegalArgumentException::new("No matching element found"));
		}
		// Remove the element
		self.elements.remove(index);
		// Optionally remove following whitespace
		if potentially_following_whitespace {
			if index < self.elements.size() {
				if self.elements.get(index).is_white_space() {
					self.elements.remove(index);
				}
			} else {
				return Err(UnsupportedOperationException::new("There is no element to remove!"));
			}
		}
	}

	//
	// Removing sequences
	//
	/// Removes the element at the given index.
	/// @param index the index of the element to remove
	fn remove_element(&self, index: i32) {
		self.elements.remove(index);
	}

	//
	// Replacing elements
	//
	/// Replaces the element at the position matched by the given matcher
	/// with the given new element.
	/// @param position the matcher to find the element to replace
	/// @param newElement the new element
	/// @throws IllegalArgumentException if no matching element is found
	fn replace(&self, position: &crate::com::github::javaparser::printer::lexicalpreservation::text_element_matcher::TextElementMatcher, new_element: &crate::com::github::javaparser::printer::lexicalpreservation::text_element::TextElement) /* thrown(java.lang.IllegalArgumentException) */ {
		let index: i32 = self.find_element(position, 0)?;
		self.elements.remove(index);
		self.elements.insert(index, new_element);
	}

	/// Replaces the element at the position matched by the given matcher
	/// with the given collection of new elements.
	/// @param position the matcher to find the element to replace
	/// @param newElements the new elements
	/// @throws IllegalArgumentException if no matching element is found
	fn replace(&self, position: &crate::com::github::javaparser::printer::lexicalpreservation::text_element_matcher::TextElementMatcher, new_elements: &java::util::Collection) /* thrown(java.lang.IllegalArgumentException) */ {
		let index: i32 = self.find_element(position, 0)?;
		self.elements.remove(index);
		self.elements.insert_all(index, new_elements as List);
	}

	//
	// Other methods
	//
	/// Generate the corresponding string by expanding all elements.
	/// @return the expanded string representation
	fn expand(&self) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		// Use the underlying list's forEach for efficiency
		self.elements.to_list().forEach(|e| sb.append(&e.expand()));
		return sb.toString();
	}

	/// Returns the number of elements.
	/// Visible for testing.
	/// @return the number of elements
	fn number_of_elements(&self) -> i32 {
		return self.elements.size();
	}

	/// Returns the element at the given index.
	/// Visible for testing.
	/// @param index the index
	/// @return the element at that index
	fn get_text_element(&self, index: i32) -> crate::com::github::javaparser::printer::lexicalpreservation::text_element::TextElement {
		return self.elements.get(index);
	}

	/// Returns the underlying list of elements.
	/// Visible for testing.
	/// <p><b>IMPORTANT:</b> This returns the internal mutable list.
	/// External modifications will affect this NodeText.
	/// @return the list of elements (mutable)
	fn get_elements(&self) -> java::util::List {
		return self.elements.to_mutable_list();
	}

	pub fn to_string(&self) -> java::lang::String {
		return "NodeText{" + self.elements.to_list() + '}';
	}
}