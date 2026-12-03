use crate::com::github::javaparser::java_token::JavaToken;
use crate::com::github::javaparser::token_range::TokenRange;
use crate::com::github::javaparser::token_types::TokenTypes;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::printer::concretesyntaxmodel::csm_token::CsmToken;
use java::util::Iterator;
use java::util::List;
use java::util::Optional;
use java::util::function::Function;
use java::util::stream::Collectors;
use java::util::stream::IntStream;

/// This class represents a group of {@link Removed} elements.
/// The {@link Removed} elements are ideally consecutive for the methods in this class to work correctly.
/// This class consists of methods that calculate information to better handle the difference application for the
/// containing {@link Removed} elements.
/// @see Iterable
/// @author ThLeu
struct RemovedGroup {
	first_element_index: java::lang::Integer,
	removed_list: java::util::List,
	is_processed: bool,
	has_only_whitespace_java_token_in_front_function: java::util::function::Function,
	has_only_whitespace_java_token_behind_function: java::util::function::Function,
	has_only_whitespace_in_front_function: java::util::function::Function,
	has_only_whitespace_behind_function: java::util::function::Function,
}

impl RemovedGroup {
	fn new(first_element_index: &java::lang::Integer, removed_list: &java::util::List) /* thrown(java.lang.IllegalArgumentException) */ -> crate::com::github::javaparser::printer::lexicalpreservation::removed_group::RemovedGroup {
		let mut self_ = RemovedGroup {
			first_element_index: null,
			removed_list: null,
			is_processed: false,
			has_only_whitespace_java_token_in_front_function: |begin| self.has_only_white_space_for_token_function(begin, |token| token.get_previous_token()),
			has_only_whitespace_java_token_behind_function: |end| self.has_only_white_space_for_token_function(end, |token| token.get_next_token()),
			has_only_whitespace_in_front_function: |token_range| has_only_whitespace_java_token_in_front_function.apply(&token_range.get_begin()),
			has_only_whitespace_behind_function: |token_range| has_only_whitespace_java_token_behind_function.apply(&token_range.get_end()),
		};

		if first_element_index == null {
			return Err(IllegalArgumentException::new("firstElementIndex should not be null"));
		}
		if removed_list == null || removed_list.isEmpty() {
			return Err(IllegalArgumentException::new("removedList should not be null or empty"));
		}
		self_.firstElementIndex = first_element_index;
		self_.removedList = removed_list;
		self_
	}

	/// Factory method to create a RemovedGroup which consists of consecutive Removed elements
	/// @param firstElementIndex the difference index at which the RemovedGroup starts
	/// @param removedList list of the consecutive Removed elements
	/// @return a RemovedGroup object
	/// @throws IllegalArgumentException if the firstElementIndex is null or the removedList is empty or null
	pub fn of(first_element_index: &java::lang::Integer, removed_list: &java::util::List) -> crate::com::github::javaparser::printer::lexicalpreservation::removed_group::RemovedGroup {
		return RemovedGroup::new(first_element_index, removed_list);
	}

	/// Marks the RemovedGroup as processed which indicates that it should not be processed again
	fn processed(&mut self) {
		self.is_processed = true;
	}

	/// Returns whether the RemovedGroup was already processed and should not be processed again
	/// @return wheter the RemovedGroup was already processed
	fn is_processed(&self) -> bool {
		return self.is_processed;
	}

	fn get_indices_being_removed(&self) -> java::util::List {
		return IntStream::range(self.first_element_index, self.first_element_index + self.removed_list.size()).boxed().collect(&Collectors::toList());
	}

	/// Returns the difference index of the last element being removed with this RemovedGroup
	/// @return the last difference incex of this RemovedGroup
	fn get_last_element_index(&self) -> java::lang::Integer {
		let indices_being_removed: List = self.get_indices_being_removed();
		return indices_being_removed.get(indices_being_removed.size() - 1);
	}

	/// Returns the first element of this RemovedGroup
	/// @return the first element of this RemovedGroup
	fn get_first_element(&self) -> crate::com::github::javaparser::printer::lexicalpreservation::removed::Removed {
		return self.removed_list.get(0);
	}

	/// Returns the last element of this RemovedGroup
	/// @return the last element of this RemovedGroup
	fn get_last_element(&self) -> crate::com::github::javaparser::printer::lexicalpreservation::removed::Removed {
		return self.removed_list.get(self.removed_list.size() - 1);
	}

	/// Returns true if the specified element is the last element of this RemovedGroup
	fn is_last_element(&self, element: &crate::com::github::javaparser::printer::lexicalpreservation::removed::Removed) -> bool {
		return self.get_last_element().equals(element);
	}

	/// Returns true if the RemovedGroup equates to a complete line
	/// This is the case if there are only spaces and tabs left on the line besides the Removed elements.
	/// <br>
	/// Example:
	/// <pre>
	/// "  [Removed] [EOL]" -> this would be a complete line, regardless of spaces or tabs before or after the [Removed] element
	/// "  [Removed] void [EOL]" -> this would not be a complete line because of the "void"
	/// "  public [Removed] [EOL]" -> this would not be a complete line because of the "public"
	/// </pre>
	/// @return true if the RemovedGroup equates to a complete line
	fn is_a_complete_line(&self) -> bool {
		return self.has_only_whitespace(&self.get_first_element(), self.has_only_whitespace_in_front_function) && self.has_only_whitespace(&self.get_last_element(), self.has_only_whitespace_behind_function);
	}

	fn has_only_whitespace(&self, start_element: &crate::com::github::javaparser::printer::lexicalpreservation::removed::Removed, has_only_whitespace_function: &java::util::function::Function) -> bool {
		let mut has_only_whitespace: bool = false;
		if start_element.is_child() {
			let csm_child: CsmChild = start_element.get_element() as CsmChild;
			let child: Node = csm_child.get_child();
			let token_range: Optional = child.get_token_range();
			if token_range.isPresent() {
				has_only_whitespace = has_only_whitespace_function.apply(&token_range.get());
			}
		} else if start_element.is_token() {
			let token: CsmToken = start_element.get_element() as CsmToken;
			if token.is_new_line() {
				has_only_whitespace = true;
			}
		}
		return has_only_whitespace;
	}

	fn has_only_white_space_for_token_function(&self, token: &crate::com::github::javaparser::java_token::JavaToken, token_function: &java::util::function::Function) -> bool {
		let token_result: Optional = token_function.apply(token);
		if token_result.isPresent() {
			if TokenTypes::is_whitespace_but_not_end_of_line(&token_result.get().get_kind()) {
				return self.has_only_white_space_for_token_function(&token_result.get(), token_function);
			}
			if TokenTypes::is_end_of_line_token(&token_result.get().get_kind()) {
				return true;
			}
			return false;
		}
		return true;
	}

	/// Returns the indentation in front of this RemovedGroup if possible.
	/// Sometimes the first deleted element may be a line break because the <code>ConcreteSyntaxModel</code> generates a line break before the members (for example FieldDeclaration).
	/// In this case a remove operation on the member will generate the deletion of the first line break.
	/// It is therefore necessary to avoid taking this element into account so we're looking for the first element that isn't a line break..
	/// For example
	/// class Foo {
	/// int x;
	/// }
	/// If there is something else than whitespace in front this element, Optional.empty() is returned.
	/// @return the indentation in front of this RemovedGroup or Optional.empty()
	fn get_indentation(&self) -> java::util::Optional {
		let mut first_element: Removed = null;
		let mut indentation: i32 = 0;
		// search for the first element which is not a new line
		let it: Iterator = self.iterator();
		while it.hasNext() {
			first_element = it.next() as Removed;
			if first_element.is_new_line() {
				continue;
			}
			break;
		}
		if first_element.is_child() {
			let csm_child: CsmChild = first_element.get_element() as CsmChild;
			let child: Node = csm_child.get_child();
			let token_range: Optional = child.get_token_range();
			if token_range.isPresent() {
				let begin: JavaToken = token_range.get().get_begin();
				if self.has_only_whitespace_java_token_in_front_function.apply(begin) {
					let mut previous_token: Optional = begin.get_previous_token();
					while previous_token.isPresent() && (TokenTypes::is_whitespace_but_not_end_of_line(&previous_token.get().get_kind())) {
						indentation += 1;
						previous_token = previous_token.get().get_previous_token();
					}
					if previous_token.isPresent() {
						if TokenTypes::is_end_of_line_token(&previous_token.get().get_kind()) {
							return Optional::of(&Integer::valueOf(indentation));
						}
						return Optional::empty();
					}
					return Optional::of(&Integer::valueOf(indentation));
				}
			}
		}
		return Optional::empty();
	}

	pub fn iterator(&self) -> java::util::Iterator {
		return Anon::new();
	}
}

impl java::lang::Iterable for RemovedGroup {}

struct Anon;

impl Anon {
	pub fn has_next(&self) -> bool {
		return current_index < removed_list.size() && removed_list.get(current_index) != null;
	}

	pub fn next(&self) -> crate::com::github::javaparser::printer::lexicalpreservation::removed::Removed {
		return removed_list.get({ let current_index_ = current_index; current_index += 1; current_index_ });
	}
}