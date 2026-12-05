use crate::com::github::javaparser::printer::lexicalpreservation::*;
use java::lang::*;
use java::util::ArrayList;
use java::util::Arrays;
use java::util::Collections;
use java::util::List;
use java::util::Objects;
use java::util::function::Predicate;

/// Default mutable implementation of {@link TextElementSequence}.
/// <p>This class wraps an existing {@code List<TextElement>} without copying it.
/// All mutations directly affect the underlying list.
/// <p>The implementation provides optimized search operations and clear semantics
/// for index-based manipulations required by lexical preservation operations.
/// @since 3.28.0
pub struct TextElementList {
	elements: List,
}

impl TextElementList {
	pub fn new(elements: &List) -> TextElementList {
		let mut self_ = TextElementList {
			elements: null,
		};

		self_.elements = Objects::requireNonNull(elements, "elements cannot be null");
		self_
	}

	/// Creates a new TextElementList containing the given elements.
	/// @param elements varargs of elements
	/// @return a new list
	pub fn of(elements: &[TextElement]) -> TextElementList {
		return TextElementList::new(ArrayList::new(&Arrays::asList(elements)));
	}

	/// Creates a new TextElementList wrapping the given list.
	/// <p><b>IMPORTANT:</b> This method wraps the list directly without copying.
	/// Modifications to the TextElementList will affect the original list.
	/// Use {@link #copyOf(List)} if you need an independent copy.
	/// <p>This method is useful for chaining operations:
	/// <pre>{@code
	/// List<TextElement> result = TextElementList.of(list.subList(0, 10))
	/// .takeWhile(TextElement::isSpaceOrTab);
	/// }</pre>
	/// @param elements the list to wrap (not copied)
	/// @return a new TextElementList wrapping the given list
	/// @throws NullPointerException if elements is null
	pub fn of(elements: &List) -> TextElementList {
		return TextElementList::new(elements);
	}

	/// Creates an empty mutable TextElementList.
	/// @return an empty list
	pub fn empty() -> TextElementList {
		return TextElementList::new(ArrayList::new());
	}

	/// Creates a new TextElementList with a copy of the given list.
	/// @param elements the list to copy
	/// @return a new list with copied elements
	/// @throws NullPointerException if elements is null
	pub fn copy_of(elements: &List) -> TextElementList {
		return TextElementList::new(ArrayList::new(elements));
	}

	// === SEARCH BY PREDICATE ===
	pub fn find_first(&self, predicate: &Predicate) -> i32 {
		Objects::requireNonNull(predicate, "predicate cannot be null");
		for i in 0..self.elements.size() {
			if predicate.test(&self.elements.get(i)) {
				return i;
			}
		}
		return -1;
	}

	pub fn find_last(&self, predicate: &Predicate) -> i32 {
		Objects::requireNonNull(predicate, "predicate cannot be null");
		{
			let mut i: i32 = self.elements.size() - 1;
			while i >= 0 {
				if predicate.test(&self.elements.get(i)) {
					return i;
				}
				i -= 1;
			}
		}
		return -1;
	}

	pub fn find_next(&self, from_index: i32, predicate: &Predicate) -> i32 {
		Objects::requireNonNull(predicate, "predicate cannot be null");
		if !self.is_valid_index(from_index) {
			return -1;
		}
		for i in from_index..self.elements.size() {
			if predicate.test(&self.elements.get(i)) {
				return i;
			}
		}
		return -1;
	}

	pub fn find_previous(&self, from_index: i32, predicate: &Predicate) -> i32 {
		Objects::requireNonNull(predicate, "predicate cannot be null");
		if from_index < 0 || from_index >= self.elements.size() {
			return -1;
		}
		{
			let mut i: i32 = from_index;
			while i >= 0 {
				if predicate.test(&self.elements.get(i)) {
					return i;
				}
				i -= 1;
			}
		}
		return -1;
	}

	// === FILTERING ===
	pub fn take_while(&self, predicate: &Predicate) -> List {
		Objects::requireNonNull(predicate, "predicate cannot be null");
		let result: List = ArrayList::new();
		for element in self.elements {
			if !predicate.test(element) {
				break;
			}
			result.add(element);
		}
		return result;
	}

	pub fn sub_list(&self, from_index: i32, to_index: i32) -> List {
		return self.elements.subList(from_index, to_index);
	}

	// === MUTATION ===
	pub fn insert(&self, index: i32, element: &TextElement) {
		Objects::requireNonNull(element, "element cannot be null");
		self.elements.add(index, element);
	}

	pub fn insert_all(&self, index: i32, elements_to_insert: &List) {
		Objects::requireNonNull(elements_to_insert, "elements cannot be null");
		self.elements.addAll(index, elements_to_insert);
	}

	pub fn remove(&self, index: i32) {
		self.elements.remove(index);
	}

	pub fn remove_range(&self, from_index: i32, to_index: i32) /* thrown(java.lang.IndexOutOfBoundsException) */ {
		if !self.is_valid_index(from_index) || !self.is_valid_index(to_index) || from_index > to_index {
			return Err(IndexOutOfBoundsException::new("Invalid range: [" + from_index + ", " + to_index + "] for size " + self.elements.size()));
		}
		// toIndex is inclusive, subList.clear() expects exclusive upper bound
		self.elements.subList(from_index, to_index + 1).clear();
	}

	// === ACCESS ===
	pub fn get(&self, index: i32) -> TextElement {
		return self.elements.get(index);
	}

	pub fn is_valid_index(&self, index: i32) -> bool {
		return index >= 0 && index < self.elements.size();
	}

	pub fn size(&self) -> i32 {
		return self.elements.size();
	}

	pub fn is_empty(&self) -> bool {
		return self.elements.isEmpty();
	}

	pub fn to_list(&self) -> List {
		return Collections::unmodifiableList(self.elements);
	}

	pub fn to_mutable_list(&self) -> List {
		return self.elements;
	}

	// === MATCHING (TERMINAL OPERATIONS) ===
	pub fn any_match(&self, predicate: &Predicate) -> bool {
		Objects::requireNonNull(predicate, "predicate cannot be null");
		for element in self.elements {
			if predicate.test(element) {
				return true;
			}
		}
		return false;
	}

	pub fn all_match(&self, predicate: &Predicate) -> bool {
		Objects::requireNonNull(predicate, "predicate cannot be null");
		for element in self.elements {
			if !predicate.test(element) {
				return false;
			}
		}
		return true;
	}

	pub fn none_match(&self, predicate: &Predicate) -> bool {
		Objects::requireNonNull(predicate, "predicate cannot be null");
		return !self.any_match(predicate);
	}

	// === ITERATION ===
	pub fn iterator(&self, from_index: i32) -> TextElementIterator {
		return TextElementIterator::new(self.elements, from_index);
	}

	pub fn to_string(&self) -> String {
		return "TextElementList{size=" + self.elements.size() + "}";
	}

	pub fn equals(&self, obj: &Object) -> bool {
		if self == obj {
			return true;
		}
		if !(java::lang::instance_of::<TextElementList>(obj)) {
			return false;
		}
		let other: TextElementList = obj as TextElementList;
		return self.elements.equals(other.elements);
	}

	pub fn hash_code(&self) -> i32 {
		return self.elements.hashCode();
	}
}

impl TextElementSequence for TextElementList {}