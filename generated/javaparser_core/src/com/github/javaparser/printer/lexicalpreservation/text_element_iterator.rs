use java::util::List;
use java::util::ListIterator;

/// Iterator that tracks its current position in a TextElement list.
/// <p>Unlike standard {@link ListIterator}, this class provides direct access
/// to the current index via {@link #currentIndex()}, which returns the index of
/// the element that was returned by the most recent call to {@link #next()} or
/// {@link #previous()}.
/// <p>This iterator is a replacement for the internal {@code ArrayIterator} class,
/// with clearer semantics and better naming. It correctly handles bidirectional
/// iteration by maintaining the current index internally.
/// @since 3.28.0
pub struct TextElementIterator {
	delegate: java::util::ListIterator,
	current_index: i32,
}

impl TextElementIterator {
	pub fn new(elements: &java::util::List, from_index: i32) -> crate::com::github::javaparser::printer::lexicalpreservation::text_element_iterator::TextElementIterator {
		let mut self_ = TextElementIterator {
			delegate: null,
			current_index: 0,
		};

		self_.delegate = elements.listIterator(from_index);
		// No element read yet
		self_.currentIndex = -1;
		self_
	}

	/// Returns the index of the element that was returned by the most recent call
	/// to {@link #next()} or {@link #previous()}.
	/// <p>This method can be called multiple times without side effects - it will
	/// always return the same value until the next call to {@link #next()},
	/// {@link #previous()}, or {@link #remove()}.
	/// <p><b>Important:</b> If neither {@link #next()} nor {@link #previous()} has
	/// been called yet, or if {@link #remove()} was called after the last call to
	/// {@link #next()} or {@link #previous()}, this method returns -1.
	/// @return the index of the current element, or -1 if no element has been read
	/// or the current element was removed
	pub fn current_index(&self) -> i32 {
		return self.current_index;
	}

	// === LISTITERATOR METHODS WITH INDEX TRACKING ===
	pub fn has_next(&self) -> bool {
		return self.delegate.hasNext();
	}

	pub fn next(&mut self) -> crate::com::github::javaparser::printer::lexicalpreservation::text_element::TextElement {
		let result: TextElement = self.delegate.next();
		// After next(), previousIndex() points to the element we just read
		self.current_index = self.delegate.previousIndex();
		return result;
	}

	pub fn has_previous(&self) -> bool {
		return self.delegate.hasPrevious();
	}

	pub fn previous(&mut self) -> crate::com::github::javaparser::printer::lexicalpreservation::text_element::TextElement {
		let result: TextElement = self.delegate.previous();
		// After previous(), nextIndex() points to the element we just read
		self.current_index = self.delegate.nextIndex();
		return result;
	}

	pub fn next_index(&self) -> i32 {
		return self.delegate.nextIndex();
	}

	pub fn previous_index(&self) -> i32 {
		return self.delegate.previousIndex();
	}

	pub fn remove(&mut self) {
		self.delegate.remove();
		// After remove, there is no current element
		self.current_index = -1;
	}

	pub fn set(&self, element: &crate::com::github::javaparser::printer::lexicalpreservation::text_element::TextElement) {
		self.delegate.set(element);
	// Current index doesn't change when replacing an element
	}

	pub fn add(&mut self, element: &crate::com::github::javaparser::printer::lexicalpreservation::text_element::TextElement) {
		self.delegate.add(element);
		// After add(), the added element becomes the current element
		self.current_index = self.delegate.previousIndex();
	}
}

impl java::util::ListIterator for TextElementIterator {}

impl java::util::Iterator for TextElementIterator {}