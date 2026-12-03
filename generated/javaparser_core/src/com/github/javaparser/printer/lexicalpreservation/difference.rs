use crate::com::github::javaparser::generated_java_parser_constants::GeneratedJavaParserConstants::LBRACE;
use crate::com::github::javaparser::generated_java_parser_constants::GeneratedJavaParserConstants::RBRACE;
use crate::com::github::javaparser::generated_java_parser_constants::GeneratedJavaParserConstants;
use crate::com::github::javaparser::java_token::JavaToken;
use crate::com::github::javaparser::java_token::Kind;
use crate::com::github::javaparser::token_types::TokenTypes;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::comments::comment::Comment;
use crate::com::github::javaparser::ast::node_types::node_with_type_arguments::NodeWithTypeArguments;
use crate::com::github::javaparser::ast::r#type::array_type::ArrayType;
use crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use crate::com::github::javaparser::ast::r#type::r#type::Type;
use crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement;
use crate::com::github::javaparser::printer::concretesyntaxmodel::csm_indent::CsmIndent;
use crate::com::github::javaparser::printer::concretesyntaxmodel::csm_unindent::CsmUnindent;
use crate::com::github::javaparser::printer::lexicalpreservation::lexical_difference_calculator::CsmChild;
use java::util;

/// A Difference should give me a sequence of elements I should find (to indicate the context) followed by a list of elements
/// to remove or to add and follow by another sequence of elements.
/// I should later be able to apply such difference to a nodeText.
pub struct Difference {
	node_text: crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText,
	node: crate::com::github::javaparser::ast::node::Node,
	diff_elements: java::util::List,
	original_elements: java::util::List,
	original_index: i32,
	diff_index: i32,
	indentation: java::util::List,
	added_indentation: bool,
}

impl Difference {
	fn new(diff_elements: &java::util::List, node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText, node: &crate::com::github::javaparser::ast::node::Node) /* thrown(java.lang.NullPointerException) */ -> crate::com::github::javaparser::printer::lexicalpreservation::difference::Difference {
		let mut self_ = Difference {
			node_text: null,
			node: null,
			diff_elements: null,
			original_elements: null,
			original_index: 0,
			diff_index: 0,
			indentation: null,
			added_indentation: false,
		};

		if node_text == null {
			return Err(NullPointerException::new("nodeText can not be null"));
		}
		self_.nodeText = node_text;
		self_.node = node;
		self_.diffElements = diff_elements;
		self_.originalElements = node_text.get_elements();
		self_.indentation = LexicalPreservingPrinter::find_indentation(node);
		self_
	}

	/*
	     * Returns the indentation used after the last line break
	     */
	fn process_indentation(&self, indentation: &mut java::util::List, prev_elements: &java::util::List) -> java::util::List {
		let list: TextElementList = TextElementList::new(prev_elements);
		let eol_index: i32 = list.find_last(TextElement::isNewline);
		// Return "indentation" as is if no EOL element was found
		if eol_index < 0 {
			return indentation;
		}
		// Find consecutive space characters after the EOL element
		indentation = TextElementList::of(&list.sub_list(eol_index + 1, &list.size())).take_while(TextElement::isWhiteSpace);
		return indentation;
	}

	/*
	     * Returns the position of the next element in the list starting from @{code fromIndex} which is a comment (Ignoring spaces)
	     * or -1 if it's not a comment.
	     */
	fn pos_of_next_comment(&self, from_index: i32, elements: &java::util::List) -> i32 {
		let list: TextElementList = TextElementList::new(elements);
		if !list.is_valid_index(from_index) {
			return -1;
		}
		let iterator: TextElementIterator = list.iterator(from_index);
		while iterator.has_next() {
			let element: TextElement = iterator.next();
			if element.is_space_or_tab() {
				continue;
			}
			if element.is_comment() {
				return iterator.current_index();
			}
			break;
		}
		return -1;
	}

	/*
	     * Returns true if the next element in the list (starting from @{code fromIndex}) is a comment
	     */
	fn is_followed_by_comment(&self, from_index: i32, elements: &java::util::List) -> bool {
		return self.pos_of_next_comment(from_index, elements) != -1;
	}

	/*
	     * Removes all elements in the list starting from @{code fromIndex}) ending to @{code toIndex})
	     */
	fn remove_elements(&self, from_index: i32, to_index: i32, elements: &java::util::List) {
		let list: TextElementList = TextElementList::new(elements);
		let iterator: TextElementIterator = list.iterator(from_index);
		{
			let mut i: i32 = from_index;
			while i <= to_index && iterator.has_next() {
				iterator.next();
				iterator.remove();
				i += 1;
			}
		}
	}

	fn indentation_block(&self) -> java::util::List {
		return IndentationCalculator::create_indentation_block();
	}

	fn is_after_l_brace(&self, node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText, node_text_index: i32) -> bool {
		if node_text_index > 0 && node_text.get_text_element(node_text_index - 1).is_token(LBRACE) {
			return true;
		}
		if node_text_index > 0 && node_text.get_text_element(node_text_index - 1).is_space_or_tab() {
			return self.is_after_l_brace(node_text, node_text_index - 1);
		}
		return false;
	}

	/// If we are at the beginning of a line, with just spaces or tabs before/after the position of the deleted element
	/// we should force the space to be the same as the current indentation.
	/// This method handles the following case if we remove the modifier {@code public} ([ ] is an indent character)
	/// {@code
	/// [ ][ ]public[ ][ ][ ]void[ ]m{}
	/// <-1-->      <---2--->
	/// 1/ current indentation
	/// 2/ these whitespaces must be removed
	/// }
	/// should produce
	/// {@code
	/// [ ][ ]void[ ]m{}
	/// }
	fn consider_enforcing_indentation(&self, node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText, node_text_index: i32) -> i32 {
		return self.consider_indentation(node_text, node_text_index, &self.indentation.size())?;
	}

	fn consider_removing_indentation(&self, node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText, node_text_index: i32) -> i32 {
		return self.consider_indentation(node_text, node_text_index, 0)?;
	}

	fn consider_indentation(&self, node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText, node_text_index: i32, number_of_characters_to_preserve: i32) -> i32 {
		let enforcing_indentation_context: EnforcingIndentationContext = self.define_enforcing_indentation_context(node_text, node_text_index);
		// the next position in the list (by default the current position)
		let mut res: i32 = node_text_index;
		if enforcing_indentation_context.extraCharacters > 0 {
			let extra_characters: i32 = if enforcing_indentation_context.extraCharacters > number_of_characters_to_preserve { enforcing_indentation_context.extraCharacters - number_of_characters_to_preserve } else { 0 };
			res = self.remove_extra_characters(node_text, enforcing_indentation_context.start, extra_characters);
			// The next position must take into account the indentation
			res = if extra_characters > 0 { res + number_of_characters_to_preserve } else { res };
		}
		if res < 0 {
			return Err(IllegalStateException::new());
		}
		return res;
	}

	fn is_enforcing_indentation_activable(&self, removed_group: &crate::com::github::javaparser::printer::lexicalpreservation::removed_group::RemovedGroup) -> bool {
		return (self.is_last_element(self.diff_elements, self.diff_index) || !(self.next_diff_element(self.diff_elements, self.diff_index).is_added())) && self.original_index < self.original_elements.size() && !removed_group.is_a_complete_line();
	}

	fn is_removing_indentation_activable(&self, removed_group: &crate::com::github::javaparser::printer::lexicalpreservation::removed_group::RemovedGroup) -> bool {
		return (self.is_last_element(self.diff_elements, self.diff_index) || !(self.next_diff_element(self.diff_elements, self.diff_index).is_added())) && self.original_index < self.original_elements.size() && removed_group.is_a_complete_line();
	}

	fn is_last_element(&self, list: &java::util::List, index: i32) -> bool {
		return index + 1 >= list.size();
	}

	fn next_diff_element(&self, list: &java::util::List, index: i32) -> crate::com::github::javaparser::printer::lexicalpreservation::difference_element::DifferenceElement {
		return list.get(index + 1);
	}

	/// Remove excess white space after deleting element.
	/// @param nodeText Contains a list of elements to analyze
	/// @param nodeTextIndex Starting position in the input list
	/// @return The current position in the list of the elements
	fn remove_extra_characters(&self, node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText, node_text_index: i32, extra_characters: i32) -> i32 {
		let mut count: i32 = 0;
		while node_text_index >= 0 && node_text_index < node_text.number_of_elements() && count < extra_characters {
			node_text.remove_element(node_text_index);
			count += 1;
		}
		return node_text_index;
	}

	/// Starting at {@code nodeTextIndex} this method tries to determine how many contiguous spaces there are between
	/// the previous end of line and the next non whitespace (or tab) character
	/// @param nodeText List of elements to analyze
	/// @param nodeTextIndex Starting position in the input list
	/// @return EnforcingIndentationContext Data structure that hold the starting position of the first whitespace char and
	/// The number of consecutive whitespace (or tab) characters
	fn define_enforcing_indentation_context(&self, node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText, start_index: i32) -> crate::com::github::javaparser::printer::lexicalpreservation::difference::EnforcingIndentationContext {
		let ctx: EnforcingContext = IndentationCalculator::analyze_enforcing_context(node_text, start_index);
		return EnforcingIndentationContext::new(&ctx.get_start_index(), &ctx.get_extra_characters());
	}

	/*
	     * An element is considered inlined if, before the line break, there are nodes in the list of elements
	     */
	fn is_inlined(&self, node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText, start_index: i32) -> bool {
		let mut inlined: bool = false;
		if start_index < node_text.number_of_elements() && start_index >= 0 {
			// at this stage startIndex points to the first element before the deleted one
			for i in start_index..node_text.number_of_elements() {
				if node_text.get_text_element(i).is_newline() {
					break;
				}
				if node_text.get_text_element(i).is_child() {
					inlined = true;
					break;
				}
			}
		}
		return inlined;
	}

	/*
	     * Returns true if the indexed element is a space or a tab
	     */
	fn is_space_or_tab_element(&self, node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText, i: i32) -> bool {
		return node_text.get_text_element(i).is_space_or_tab();
	}

	/// Node that we have calculate the Difference we can apply to a concrete NodeText, modifying it according
	/// to the difference (adding and removing the elements provided).
	fn apply(&mut self) /* thrown(java.lang.UnsupportedOperationException) */ {
		ReshuffledDiffElementExtractor::of(self.node_text).extract(self.diff_elements);
		let removed_groups: Map = self.combine_removed_elements_to_removed_groups();
		loop {
			let is_left_over_diff_element: bool = self.apply_left_over_diff_elements();
			let is_left_over_original_element: bool = self.apply_left_over_original_elements()?;
			if !is_left_over_diff_element && !is_left_over_original_element {
				let diff_element: DifferenceElement = self.diff_elements.get(self.diff_index);
				if diff_element.is_added() {
					self.apply_added_diff_element(diff_element as Added);
				} else {
					let original_element: TextElement = self.original_elements.get(self.original_index);
					let original_element_is_child: bool = java::lang::instance_of::<ChildTextElement>(original_element);
					let original_element_is_token: bool = java::lang::instance_of::<TokenTextElement>(original_element);
					if diff_element.is_kept() {
						self.apply_kept_diff_element(diff_element as Kept, original_element, original_element_is_child, original_element_is_token)?;
					} else if diff_element.is_removed() {
						let removed: Removed = diff_element as Removed;
						self.apply_removed_diff_element(&removed_groups.get(removed), removed, original_element, original_element_is_child, original_element_is_token)?;
					} else {
						return Err(UnsupportedOperationException::new("Unable to apply operations from " + diff_element.getClass().getSimpleName() + " to " + original_element.getClass().getSimpleName()));
					}
				}
			}
			if !(self.diff_index < self.diff_elements.size() || self.original_index < self.original_elements.size()) {
				break;
			}
		}
	}

	fn apply_left_over_original_elements(&mut self) -> bool {
		let mut is_left_over_element: bool = false;
		if self.diff_index >= self.diff_elements.size() && self.original_index < self.original_elements.size() {
			let original_element: TextElement = self.original_elements.get(self.original_index);
			if original_element.is_white_space_or_comment() {
				self.original_index += 1;
			} else {
				return Err(UnsupportedOperationException::new("NodeText: " + self.node_text + ". Difference: " + self + " " + original_element));
			}
			is_left_over_element = true;
		}
		return is_left_over_element;
	}

	fn apply_left_over_diff_elements(&mut self) -> bool {
		let mut is_left_over_element: bool = false;
		if self.diff_index < self.diff_elements.size() && self.original_index >= self.original_elements.size() {
			let diff_element: DifferenceElement = self.diff_elements.get(self.diff_index);
			if diff_element.is_kept() {
				self.diff_index += 1;
			} else if diff_element.is_added() {
				let added_element: Added = diff_element as Added;
				if added_element.is_indent() {
					self.add_indent();
				} else if added_element.is_unindent() {
					self.remove_indent();
				} else {
					self.node_text.add_element(self.original_index, &added_element.to_text_element()?);
					self.original_index += 1;
				}
				self.diff_index += 1;
			} else {
				// let's forget this element
				self.diff_index += 1;
			}
			is_left_over_element = true;
		}
		return is_left_over_element;
	}

	/// Maps all Removed elements as keys to their corresponding RemovedGroup.
	/// A RemovedGroup contains all consecutive Removed elements.
	/// <br>
	/// Example:
	/// <pre>
	/// Elements: Kept|Removed1|Removed2|Kept|Removed3|Added|Removed4
	/// Groups:        <----Group1---->       Group2         Group3
	/// Keys:          Removed1+Removed2      Removed3       Removed4
	/// </pre>
	/// @return Map with all Removed elements as keys to their corresponding RemovedGroup
	fn combine_removed_elements_to_removed_groups(&self) -> java::util::Map {
		let removed_elements_map: Map = self.group_consecutive_removed_elements();
		let removed_groups: List = ArrayList::new();
		for entry in removed_elements_map.entrySet() {
			removed_groups.add(&RemovedGroup::of(&entry.getKey(), &entry.getValue()));
		}
		let map: Map = HashMap::new();
		for removed_group in removed_groups {
			for index in removed_group {
				map.put(index, removed_group);
			}
		}
		return map;
	}

	fn group_consecutive_removed_elements(&self) -> java::util::Map {
		let removed_elements_map: Map = HashMap::new();
		let mut first_element: Integer = null;
		for i in 0..self.diff_elements.size() {
			let diff_element: DifferenceElement = self.diff_elements.get(i);
			if diff_element.is_removed() {
				if first_element == null {
					first_element = i;
				}
				removed_elements_map.computeIfAbsent(first_element, |key| ArrayList::new()).add(diff_element as Removed);
			} else {
				first_element = null;
			}
		}
		return removed_elements_map;
	}

	fn apply_removed_diff_element(&mut self, removed_group: &crate::com::github::javaparser::printer::lexicalpreservation::removed_group::RemovedGroup, removed: &crate::com::github::javaparser::printer::lexicalpreservation::removed::Removed, original_element: &crate::com::github::javaparser::printer::lexicalpreservation::text_element::TextElement, original_element_is_child: bool, original_element_is_token: bool) /* thrown(java.lang.AssertionError | java.lang.IllegalStateException | java.lang.UnsupportedOperationException) */ {
		if removed.is_child() && original_element_is_child {
			let original_element_child: ChildTextElement = original_element as ChildTextElement;
			if original_element_child.is_comment() {
				// We expected to remove a proper node but we found a comment in between.
				// If the comment is associated to the node we want to remove we remove it as well, otherwise we keep it
				let comment: Comment = original_element_child.get_child() as Comment;
				if !comment.is_orphan() && comment.get_commented_node().isPresent() && comment.get_commented_node().get().equals(&removed.get_child()?) {
					self.node_text.remove_element(self.original_index);
				} else {
					self.original_index += 1;
				}
			} else {
				// If we delete the first element, it is possible that there is an indentation to be deleted which is
				// stored in the parent node.
				let mut parent_node_text: NodeText = NodeText::new();
				let mut indentation_tokens: List = ArrayList::new();
				if self.original_index == 0 && removed.get_child()?.get_parent_node().isPresent() {
					let mut starting_node_for_finding_indentation: Node = removed.get_child()?;
					let parent_node: Node = removed.get_child()?.get_parent_node().get();
					parent_node_text = LexicalPreservingPrinter::get_or_create_node_text(parent_node);
					// so the previous indentation is defined in the parent node of the method declaration.
					if !parent_node_text.get_elements().isEmpty() && parent_node.get_parent_node().isPresent() && parent_node_text.get_text_element(0).equals(&self.node_text.get_text_element(self.original_index)) {
						starting_node_for_finding_indentation = parent_node;
						parent_node_text = LexicalPreservingPrinter::get_or_create_node_text(&parent_node.get_parent_node().get());
					}
					indentation_tokens = LexicalPreservingPrinter::find_indentation(starting_node_for_finding_indentation);
				}
				self.node_text.remove_element(self.original_index);
				// then we want to enforce the indentation.
				if self.is_enforcing_indentation_activable(removed_group) {
					// Since the element has been deleted we try to start the analysis from the element following the
					// one that was deleted
					self.original_index = self.consider_enforcing_indentation(self.node_text, self.original_index)?;
				}
				// If in front we have one space and before also we had space let's drop one space
				if self.original_elements.size() > self.original_index && self.original_index > 0 {
					if self.original_elements.get(self.original_index).is_white_space() && self.original_elements.get(self.original_index - 1).is_white_space() {
						// OR or if the next change is to keep the element
						if (self.diff_index + 1) == self.diff_elements.size() || (self.diff_elements.get(self.diff_index + 1).is_kept()) {
							self.original_elements.remove({ let original_index_ = self.original_index; self.original_index -= 1; original_index_ });
						}
					}
				}
				// If so, it should also be deleted.
				if self.is_followed_by_comment(self.original_index, self.original_elements) {
					let index_of_next_comment: i32 = self.pos_of_next_comment(self.original_index, self.original_elements);
					self.remove_elements(self.original_index, index_of_next_comment, self.original_elements);
				}
				if self.is_removing_indentation_activable(removed_group) {
					// Since the element has been deleted we try to start the analysis from the previous element
					self.original_index = self.consider_removing_indentation(self.node_text, self.original_index)?;
					// the same line as a method declaration.
					if self.original_index == 0 && !indentation_tokens.isEmpty() && !self.is_inlined(self.node_text, self.original_index) {
						for indentation_token in indentation_tokens {
							parent_node_text.remove_element(&parent_node_text.find_element(&indentation_token.and(&indentation_token.match_by_range())));
						}
					}
				}
				self.diff_index += 1;
			}
		} else if removed.is_child() && original_element.is_comment() {
			// removing the comment first
			self.node_text.remove_element(self.original_index);
			if self.is_removing_indentation_activable(removed_group) {
				self.original_index = self.consider_removing_indentation(self.node_text, self.original_index)?;
			}
		} else if removed.is_token() && original_element_is_token && (// element always has the current operating system's EOL as type
		removed.get_token_type()? == (original_element as TokenTextElement).get_token_kind() || ((original_element as TokenTextElement).get_token().get_category()?.is_end_of_line() && removed.is_new_line())) {
			self.node_text.remove_element(self.original_index);
			self.diff_index += 1;
		} else if (removed.is_white_space_not_eol() || java::lang::instance_of::<CsmIndent>(removed.get_element()) || java::lang::instance_of::<CsmUnindent>(removed.get_element())) && original_element.is_space_or_tab() {
			// remove the current space
			self.node_text.remove_element(self.original_index);
		} else if original_element_is_token && original_element.is_white_space_or_comment() {
			self.original_index += 1;
			// skip the newline token which may be generated unnecessarily by the concrete syntax pattern
			if removed.is_new_line() {
				self.diff_index += 1;
			}
		} else if original_element.is_literal() {
			self.node_text.remove_element(self.original_index);
			self.diff_index += 1;
		} else if removed.is_primitive_type() {
			if original_element.is_primitive() {
				self.node_text.remove_element(self.original_index);
				self.diff_index += 1;
			} else {
				return Err(UnsupportedOperationException::new("removed " + removed.get_element() + " vs " + original_element));
			}
		} else if removed.is_white_space() || java::lang::instance_of::<CsmIndent>(removed.get_element()) || java::lang::instance_of::<CsmUnindent>(removed.get_element()) {
			self.diff_index += 1;
		} else if original_element.is_white_space() {
			self.original_index += 1;
		} else if removed.is_child() {
			// see issue #3721 this case is linked for example to a change of type of variable declarator
			self.node_text.remove_element(self.original_index);
			self.diff_index += 1;
		} else if original_element.is_child() && removed.is_token() {
			// see issue #4747 this case is linked for example to a change of the annotation name
			// This happens because changing a name results in the creation of a token when the syntax of the modified
			// node is evaluated, whereas parsing an annotation results in a representation containing a child node
			// (representing the annotation name). When the annotation name is modified, the element to be deleted (the
			// child node) is compared with the token containing the character string representing the new annotation
			// name.
			self.node_text.remove_element(self.original_index);
			self.diff_index += 1;
		} else {
			return Err(UnsupportedOperationException::new("removed " + removed.get_element() + " vs " + original_element));
		}
		self.clean_the_line_of_left_over_space(removed_group, removed);
	}

	/// Cleans the line of left over space if there is unnecessary indentation and the element will not be replaced
	fn clean_the_line_of_left_over_space(&mut self, removed_group: &crate::com::github::javaparser::printer::lexicalpreservation::removed_group::RemovedGroup, removed: &crate::com::github::javaparser::printer::lexicalpreservation::removed::Removed) {
		if self.original_index >= self.original_elements.size() {
			// if all elements were already processed there is nothing to do
			return;
		}
		// because in this case we are trying to remove the indentation of the next child element
		if !removed_group.is_processed() && removed_group.is_last_element(removed) && removed_group.is_a_complete_line() && !removed.is_new_line() {
			let last_element_index: Integer = removed_group.get_last_element_index();
			let indentation: Optional = removed_group.get_indentation();
			if indentation.isPresent() && !self.is_replaced(last_element_index) {
				for i in 0..indentation.get() {
					if self.original_elements.get(self.original_index).is_space_or_tab() {
						// If the current element is a space, remove it
						self.node_text.remove_element(self.original_index);
					} else if self.original_index >= 1 && self.original_elements.get(self.original_index - 1).is_space_or_tab() {
						// If the current element is not a space itself we remove the space in front of (before) it
						self.node_text.remove_element(self.original_index - 1);
						self.original_index -= 1;
					}
					// Remove remaining newline character if needed
					if self.node_text.get_text_element(self.original_index).is_newline() {
						self.node_text.remove_element(self.original_index);
						self.original_index = if self.original_index > 0 { let v = self.original_index; self.original_index -= 1; v } else { 0 };
					}
				}
			}
			// Mark RemovedGroup as processed
			removed_group.processed();
		}
	}

	// note:
	// increment originalIndex if we want to keep the original element
	// increment diffIndex if we want to skip the diff element
	fn apply_kept_diff_element(&mut self, kept: &crate::com::github::javaparser::printer::lexicalpreservation::kept::Kept, original_element: &crate::com::github::javaparser::printer::lexicalpreservation::text_element::TextElement, original_element_is_child: bool, original_element_is_token: bool) /* thrown(java.lang.IllegalStateException | java.lang.UnsupportedOperationException) */ {
		if original_element.is_comment() {
			self.original_index += 1;
		} else if kept.is_child() && java::lang::instance_of::<Comment>((kept.get_element() as CsmChild).get_child()) {
			self.diff_index += 1;
		} else if kept.is_child() && original_element_is_child {
			self.diff_index += 1;
			self.original_index += 1;
		} else if kept.is_child() && original_element_is_token {
			if original_element.is_white_space_or_comment() {
				self.original_index += 1;
			} else if original_element.is_identifier() && self.is_node_with_type_arguments(kept) {
				self.diff_index += 1;
				// skip all token related to node with type argument declaration
				// for example:
				// List i : in this case originalElement is "List" and the next token is space. There is nothing to
				// skip. in the originalElements list.
				// List<String> i : in this case originalElement is "List" and the next token is
				// "<" so we have to skip all the tokens which are used in the typed argument declaration
				// [<][String][>](3 tokens) in the originalElements list.
				// List<List<String>> i : in this case originalElement is "List" and the next
				// token is "<" so we have to skip all the tokens which are used in the typed arguments declaration
				// [<][List][<][String][>][>](6 tokens) in the originalElements list.
				let step: i32 = self.get_index_to_next_token_element(original_element as TokenTextElement, 0);
				self.original_index += step;
				self.original_index += 1;
			} else if original_element.is_identifier() && self.is_type_with_fully_qualified_name(kept) {
				self.diff_index += 1;
				// skip all token related to node with the fully qualified name
				// for example:
				// java.lang.Object is represented in originalElement as a list of tokens "java", ".", "lang", ".",
				// "Object".
				// So we have to skip 5 tokens.
				let step: i32 = self.get_index_to_next_token_element(original_element as TokenTextElement, kept);
				self.original_index += step;
				// positioning on the next token
				self.original_index += 1;
			} else if (original_element.is_identifier() || original_element.is_keyword()) && self.is_array_type(kept) {
				let token_to_skip: i32 = self.get_index_to_next_token_element_in_array_type(original_element as TokenTextElement, &self.get_array_level(kept));
				self.diff_index += 1;
				self.original_index += token_to_skip;
				self.original_index += 1;
			} else if original_element.is_identifier() {
				self.original_index += 1;
				self.diff_index += 1;
			} else if kept.is_primitive_type() {
				self.original_index += 1;
				self.diff_index += 1;
			} else {
				// original is a token so we keep it (for example an unexpected semicolon)
				self.original_index += 1;
			}
		} else if kept.is_token() && original_element_is_token {
			let original_text_token: TokenTextElement = original_element as TokenTextElement;
			if kept.get_token_type()? == original_text_token.get_token_kind() {
				self.original_index += 1;
				self.diff_index += 1;
			} else if kept.is_new_line() && original_text_token.is_newline() {
				self.original_index += 1;
				self.diff_index += 1;
			} else if kept.is_new_line() && original_text_token.is_space_or_tab() {
				self.original_index += 1;
			} else if kept.is_white_space_or_comment() {
				self.diff_index += 1;
			} else if original_text_token.is_white_space_or_comment() {
				self.original_index += 1;
			} else if !kept.is_new_line() && original_text_token.is_separator() {
				// case where originalTextToken is a separator like ";" and
				// kept is not a new line or whitespace for example "}"
				// see issue 2351
				self.original_index += 1;
			} else {
				return Err(UnsupportedOperationException::new("Csm token " + kept.get_element() + " NodeText TOKEN " + original_text_token));
			}
		} else if kept.is_token() && original_element_is_child {
			self.diff_index += 1;
		} else if kept.is_white_space() {
			self.diff_index += 1;
		} else if kept.is_indent() {
			self.diff_index += 1;
		} else if kept.is_unindent() {
			// Nothing to do
			self.diff_index += 1;
		} else {
			return Err(UnsupportedOperationException::new("kept " + kept.get_element() + " vs " + original_element));
		}
	}

	/*
	     * Returns the array level if the DifferenceElement is a CsmChild representing an ArrayType else 0
	     */
	fn get_array_level(&self, element: &crate::com::github::javaparser::printer::lexicalpreservation::difference_element::DifferenceElement) -> i32 {
		let csm_elem: CsmElement = element.get_element();
		if self.is_array_type(element) {
			let child: Node = (csm_elem as CsmChild).get_child();
			return (child as ArrayType).get_array_level();
		}
		return 0;
	}

	/*
	     * Returns true if the DifferenceElement is a CsmChild representing an ArrayType
	     */
	fn is_array_type(&self, element: &crate::com::github::javaparser::printer::lexicalpreservation::difference_element::DifferenceElement) -> bool {
		let csm_elem: CsmElement = element.get_element();
		return java::lang::instance_of::<CsmChild>(csm_elem) && java::lang::instance_of::<ArrayType>((csm_elem as CsmChild).get_child());
	}

	/*
	     * Returns true if the DifferenceElement is a CsmChild which represents a type with fully qualified name
	     */
	fn is_type_with_fully_qualified_name(&self, element: &crate::com::github::javaparser::printer::lexicalpreservation::difference_element::DifferenceElement) -> bool {
		if !element.is_child() {
			return false;
		}
		let child: CsmChild = element.get_element() as CsmChild;
		if !java::lang::class_of::<ClassOrInterfaceType>().isAssignableFrom(&child.get_child().getClass()) {
			return false;
		}
		return (child.get_child() as ClassOrInterfaceType).get_scope().isPresent();
	}

	/*
	     * Returns true if the DifferenceElement is a CsmChild with type arguments
	     */
	fn is_node_with_type_arguments(&self, element: &crate::com::github::javaparser::printer::lexicalpreservation::difference_element::DifferenceElement) -> bool {
		if !element.is_child() {
			return false;
		}
		let child: CsmChild = element.get_element() as CsmChild;
		if !java::lang::class_of::<NodeWithTypeArguments>().isAssignableFrom(&child.get_child().getClass()) {
			return false;
		}
		let type_args: Optional = (child.get_child() as NodeWithTypeArguments).get_type_arguments();
		return type_args.isPresent() && type_args.get().size() > 0;
	}

	/*
	     * Try to resolve the number of token to skip in the original list to match
	     * a ClassOrInterfaceType with a list of tokens like "java", ".", "lang", ".", "Object"
	     */
	fn get_index_to_next_token_element(&self, element: &crate::com::github::javaparser::printer::lexicalpreservation::token_text_element::TokenTextElement, kept: &crate::com::github::javaparser::printer::lexicalpreservation::difference_element::DifferenceElement) -> i32 {
		// number of token to skip
		let mut step: i32 = 0;
		// verify if the DifferenceElement is a ClassOrInterfaceType with a fully qualified name
		if !self.is_type_with_fully_qualified_name(kept) {
			return 0;
		}
		let child: CsmChild = kept.get_element() as CsmChild;
		// split the type fully qualified node name to an array of tokens
		let parts: [String; _] = (child.get_child() as ClassOrInterfaceType).get_name_with_scope().split("\\.");
		let mut token: JavaToken = element.get_token();
		for part in parts {
			if part.equals(&token.as_string()) {
				// get 'dot' token
				token = token.get_next_token().get();
				if !".".equals(&token.as_string()) {
					break;
				}
				// get the next part
				token = token.get_next_token().get();
				step += 2;
				continue;
			}
			// there is no match so we don't have token to skip
			step = 0;
			break;
		}
		return step;
	}

	/*
	     * Returns the number of tokens to skip in originalElements list to synchronize it with the DiffElements list
	     * This is due to the fact that types are considered as token in the originalElements list.
	     * For example,
	     * List<String> is represented by 4 tokens ([List][<][String][>]) while it's a CsmChild element in the DiffElements list
	     * So in this case, getIndexToNextTokenElement(..) on the [List] token returns 3 because we have to skip 3 tokens ([<][String][>]) to synchronize
	     * DiffElements list and originalElements list
	     * The end of recursivity is reached when there is no next token or if the nested diamond operators are totally managed, to take into account this type of declaration
	     * List <List<String>> l
	     * Be careful, this method must be call only if diamond operator could be found in the sequence
	     *
	     * @Param TokenTextElement the token currently analyzed
	     * @Param int the number of nested diamond operators
	     * @return the number of token to skip in originalElements list
	     */
	fn get_index_to_next_token_element(&self, element: &crate::com::github::javaparser::printer::lexicalpreservation::token_text_element::TokenTextElement, mut nested_diamond_operator: i32) -> i32 {
		// number of token to skip
		let mut step: i32 = 0;
		let next: Optional = element.get_token().get_next_token();
		if !next.isPresent() {
			return step;
		}
		// because there is a token, first we need to increment the number of token to skip
		step += 1;
		// manage nested diamond operators by incrementing the level on LT token and decrementing on GT
		let next_token: JavaToken = next.get();
		let kind: Kind = Kind::value_of(&next_token.get_kind())?;
		if self.is_diamond_operator(kind) {
			if crate::com::github::javaparser::java_token::Kind::Gt.equals(kind) {
				nested_diamond_operator -= 1;
			}else {nested_diamond_operator += 1;
			}
		}
		// for example in this declaration List <String> a;
		if nested_diamond_operator == 0 && !next_token.get_category()?.is_whitespace() {
			return step;
		}
		// recursively analyze token to skip
		return step += self.get_index_to_next_token_element(TokenTextElement::new(next_token), nested_diamond_operator);
	}

	/*
	     * Returns the number of tokens to skip in originalElements list to synchronize it with the DiffElements list
	     */
	fn get_index_to_next_token_element_in_array_type(&self, element: &crate::com::github::javaparser::printer::lexicalpreservation::token_text_element::TokenTextElement, mut array_level: i32) -> i32 {
		// number of token to skip
		let mut step: i32 = 0;
		let next: Optional = element.get_token().get_next_token();
		if !next.isPresent() {
			return step;
		}
		// because there is a token, first we need to increment the number of token to skip
		step += 1;
		// manage array Level by decrementing the level on right bracket token
		let next_token: JavaToken = next.get();
		let kind: Kind = Kind::value_of(&next_token.get_kind())?;
		if self.is_bracket(kind) {
			if crate::com::github::javaparser::java_token::Kind::Rbracket.equals(kind) {
				array_level -= 1;
			}
		}
		// for example in this declaration int [] a;
		if array_level == 0 && !next_token.get_category()?.is_whitespace() {
			return step;
		}
		// recursively analyze token to skip
		return step += self.get_index_to_next_token_element_in_array_type(TokenTextElement::new(next_token), array_level)?;
	}

	/*
	     * Returns true if the token is possibly a diamond operator
	     */
	fn is_diamond_operator(&self, kind: &crate::com::github::javaparser::java_token::Kind) -> bool {
		return crate::com::github::javaparser::java_token::Kind::Gt.equals(kind) || crate::com::github::javaparser::java_token::Kind::Lt.equals(kind);
	}

	/*
	     * Returns true if the token is a bracket
	     */
	fn is_bracket(&self, kind: &crate::com::github::javaparser::java_token::Kind) -> bool {
		return crate::com::github::javaparser::java_token::Kind::Lbracket.equals(kind) || crate::com::github::javaparser::java_token::Kind::Rbracket.equals(kind);
	}

	fn next_is_right_brace(&self, index: i32) -> bool {
		let elements: List = self.original_elements.subList(index, &self.original_elements.size());
		for element in elements {
			if !element.is_space_or_tab() {
				return element.is_token(RBRACE);
			}
		}
		return false;
	}

	fn add_indent(&self) {
		for i in 0..crate::com::github::javaparser::printer::lexicalpreservation::indentation_constants::IndentationConstants::STANDARD_INDENTATION_SIZE {
			self.indentation.add(TokenTextElement::new(GeneratedJavaParserConstants.SPACE));
		}
	}

	fn remove_indent(&self) {
		{
			let mut i: i32 = 0;
			while i < crate::com::github::javaparser::printer::lexicalpreservation::indentation_constants::IndentationConstants::STANDARD_INDENTATION_SIZE && !self.indentation.isEmpty() {
				self.indentation.remove(self.indentation.size() - 1);
				i += 1;
			}
		}
	}

	fn apply_added_diff_element(&mut self, added: &crate::com::github::javaparser::printer::lexicalpreservation::added::Added) /* thrown(java.lang.IllegalStateException | java.lang.UnsupportedOperationException) */ {
		if added.is_indent() {
			self.add_indent();
			self.added_indentation = true;
			self.diff_index += 1;
			return;
		}
		if added.is_unindent() {
			self.remove_indent();
			self.added_indentation = false;
			self.diff_index += 1;
			return;
		}
		let added_text_element: TextElement = added.to_text_element()?;
		let mut used: bool = false;
		let is_previous_element_newline: bool = (self.original_index > 0) && self.original_elements.get(self.original_index - 1).is_newline();
		if is_previous_element_newline {
			let elements: List = self.process_indentation(self.indentation, &self.original_elements.subList(0, self.original_index - 1));
			let next_is_right_brace: bool = self.next_is_right_brace(self.original_index);
			for e in elements {
				if !next_is_right_brace && java::lang::instance_of::<TokenTextElement>(e) && self.original_elements.get(self.original_index).is_token(&(e as TokenTextElement).get_token_kind()) {
					self.original_index += 1;
				} else {
					self.node_text.add_element({ let original_index_ = self.original_index; self.original_index += 1; original_index_ }, e);
				}
			}
		} else if self.is_after_l_brace(self.node_text, self.original_index) && !self.is_a_replacement(self.diff_index) {
			if added_text_element.is_newline() {
				used = true;
			}
			self.node_text.add_element({ let original_index_ = self.original_index; self.original_index += 1; original_index_ }, TokenTextElement::new(&TokenTypes::eol_token_kind()));
			// This remove the space in "{ }" when adding a new line
			while self.original_index >= 2 && self.original_elements.get(self.original_index - 2).is_space_or_tab() {
				self.original_elements.remove(self.original_index - 2);
				self.original_index -= 1;
			}
			for e in self.process_indentation(self.indentation, &self.original_elements.subList(0, self.original_index - 1)) {
				self.node_text.add_element({ let original_index_ = self.original_index; self.original_index += 1; original_index_ }, e);
			}
			// inserted by us in this transformation we do not want to insert it again
			if !self.added_indentation {
				for e in self.indentation_block() {
					self.node_text.add_element({ let original_index_ = self.original_index; self.original_index += 1; original_index_ }, e);
				}
			}
		}
		if !used {
			// Handling trailing comments
			let sufficient_tokens_remain_to_skip: bool = self.node_text.number_of_elements() > self.original_index + 2;
			let current_is_a_comment: bool = self.node_text.get_text_element(self.original_index).is_comment();
			let previous_is_a_comment: bool = self.original_index > 0 && self.node_text.get_text_element(self.original_index - 1).is_comment();
			let current_is_newline: bool = self.node_text.get_text_element(self.original_index).is_newline();
			let is_first_element: bool = self.original_index == 0;
			let previous_is_white_space: bool = self.original_index > 0 && self.node_text.get_text_element(self.original_index - 1).is_white_space();
			let comment_is_before_added_element: bool = current_is_a_comment && added_text_element.get_range().isPresent() && self.node_text.get_text_element(self.original_index).get_range().map(|range| range.is_before(&added_text_element.get_range().get())).orElse(false);
			if sufficient_tokens_remain_to_skip && current_is_a_comment && comment_is_before_added_element {
				// Need to get behind the comment:
				// FIXME: Why 2? This comment and the next newline?
				self.original_index += 2;
				// Defer originalIndex increment
				self.node_text.add_element(self.original_index, added_text_element);
				// We want to adjust the indentation while considering the new element that we added
				self.original_index = self.adjust_indentation(self.indentation, self.node_text, self.original_index, false)?;
				// Now we can increment
				self.original_index += 1;
			} else if current_is_newline && previous_is_a_comment {
				/* 
	                 * Manage the case where we want to add an element, after an expression which is followed by a comment on the same line.
	                 * This is not the same case as the one who handles the trailing comments, because in this case the node text element is a new line (not a comment)
	                 * For example : {@code private String a; // this is a }
	                 */ 
				// Insert after the new line which follows this comment.
				self.original_index += 1;
				// We want to adjust the indentation while considering the new element that we added
				self.original_index = self.adjust_indentation(self.indentation, self.node_text, self.original_index, false)?;
				// Defer originalIndex increment
				self.node_text.add_element(self.original_index, added_text_element);
				// Now we can increment.
				self.original_index += 1;
			} else if current_is_newline && added_text_element.is_child() {
				// not <code>  \nvalue();</code> --> this case appears on member replacement for example
				if !is_previous_element_newline && !is_first_element && !previous_is_white_space {
					// Insert after the new line
					self.original_index += 1;
					// We want to adjust the indentation while considering the new element that we
					// added
					self.original_index = self.adjust_indentation(self.indentation, self.node_text, self.original_index, false)?;
				}
				self.node_text.add_element(self.original_index, added_text_element);
				self.original_index += 1;
			} else {
				self.node_text.add_element(self.original_index, added_text_element);
				self.original_index += 1;
			}
		}
		if added_text_element.is_newline() {
			let followed_by_unindent: bool = self.is_followed_by_unindent(self.diff_elements, self.diff_index);
			let next_is_right_brace: bool = self.next_is_right_brace(self.original_index);
			let next_is_new_line: bool = self.original_elements.get(self.original_index).is_newline();
			if (!next_is_new_line && !next_is_right_brace) || followed_by_unindent {
				self.original_index = self.adjust_indentation(self.indentation, self.node_text, self.original_index, followed_by_unindent)?;
			}
		}
		self.diff_index += 1;
	}

	/*
	     * Returns true if the next element in the list is an added element of type CsmUnindent
	     */
	fn is_followed_by_unindent(&self, diff_elements: &java::util::List, diff_index: i32) -> bool {
		let next_index_value: i32 = diff_index + 1;
		return (next_index_value) < diff_elements.size() && diff_elements.get(next_index_value).is_added() && java::lang::instance_of::<CsmUnindent>(diff_elements.get(next_index_value).get_element());
	}

	fn adjust_indentation(&self, indentation: &java::util::List, node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText, mut node_text_index: i32, followed_by_unindent: bool) -> i32 {
		let mut indentation_adj: List = self.process_indentation(indentation, &node_text.get_elements().subList(0, node_text_index - 1));
		if node_text_index < node_text.number_of_elements() && node_text.get_text_element(node_text_index).is_token(RBRACE) {
			indentation_adj = indentation_adj.subList(0, indentation_adj.size() - Math::min(crate::com::github::javaparser::printer::lexicalpreservation::indentation_constants::IndentationConstants::STANDARD_INDENTATION_SIZE, &indentation_adj.size()));
		} else if followed_by_unindent {
			indentation_adj = indentation_adj.subList(0, &Math::max(0, indentation_adj.size() - crate::com::github::javaparser::printer::lexicalpreservation::indentation_constants::IndentationConstants::STANDARD_INDENTATION_SIZE));
		}
		for e in indentation_adj {
			if (node_text_index < node_text.number_of_elements()) && node_text.get_text_element(node_text_index).is_space_or_tab() {
				node_text_index += 1;
			} else {
				node_text.get_elements().add({ let node_text_index_ = node_text_index; node_text_index += 1; node_text_index_ }, e);
			}
		}
		if node_text_index < 0 {
			return Err(IllegalStateException::new());
		}
		return node_text_index;
	}

	/*
	     * Returns true if the current <code>Added</code> element is preceded by a <code>Removed</code> element.
	     */
	fn is_a_replacement(&self, diff_index: i32) -> bool {
		return (diff_index > 0) && self.diff_elements.get(diff_index).is_added() && self.diff_elements.get(diff_index - 1).is_removed();
	}

	/*
	     * Returns true if the current <code>Removed</code> element is followed by a <code>Added</code> element.
	     */
	fn is_replaced(&self, diff_index: i32) -> bool {
		return (diff_index < self.diff_elements.size() - 1) && self.diff_elements.get(diff_index + 1).is_added() && self.diff_elements.get(diff_index).is_removed();
	}

	pub fn to_string(&self) -> java::lang::String {
		return "Difference{" + self.diff_elements + '}';
	}
}

/*
     * This data structure class hold the starting position of the first whitespace char
     * and the number of consecutive whitespace (or tab) characters
     */
struct EnforcingIndentationContext {
	start: i32,
	extra_characters: i32,
}

impl EnforcingIndentationContext {
	pub fn new(start: i32) -> crate::com::github::javaparser::printer::lexicalpreservation::difference::EnforcingIndentationContext {
		let mut self_ = EnforcingIndentationContext::new(start, 0);
		self_
	}

	pub fn new(start: i32, extra_characters: i32) -> crate::com::github::javaparser::printer::lexicalpreservation::difference::EnforcingIndentationContext {
		let mut self_ = EnforcingIndentationContext {
			start: 0,
			extra_characters: 0,
		};

		self_.start = start;
		self_.extraCharacters = extra_characters;
		self_
	}
}