use java::util::List;
use java::util::ListIterator;

/// A generic iterator that tracks the index of the current element.
/// <p>This iterator wraps a standard {@link ListIterator} and maintains
/// the index of the most recently read element, which can be accessed via
/// {@link #currentIndex()}.
/// <p>This class provides a generic implementation that can be used with any
/// type of list elements. It correctly handles bidirectional iteration by
/// tracking the current index internally.
/// <p>This iterator is particularly useful for operations that need to know
/// the position of elements during iteration, such as calculating
/// correspondences between lists or tracking modifications.
/// @param <T> the type of elements in the list
/// @since 3.28.0
pub struct IndexTrackingIterator<T> {
	delegate: java::util::ListIterator,
	current_index: i32,
}

impl<T> IndexTrackingIterator {
	pub fn new(elements: &java::util::List) -> crate::com::github::javaparser::printer::lexicalpreservation::index_tracking_iterator::IndexTrackingIterator {
		let mut self_ = IndexTrackingIterator::new(elements, 0);
		self_
	}

	pub fn new(elements: &java::util::List, from_index: i32) -> crate::com::github::javaparser::printer::lexicalpreservation::index_tracking_iterator::IndexTrackingIterator {
		let mut self_ = IndexTrackingIterator {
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
	/// <p><b>Note:</b> In the legacy {@code ArrayIterator} class, this method was
	/// named {@code index()}. It has been renamed to {@code currentIndex()} for
	/// better clarity and consistency.
	/// @return the index of the current element, or -1 if no element has been read
	/// or the current element was removed
	pub fn current_index(&self) -> i32 {
		return self.current_index;
	}

	// === LISTITERATOR METHODS WITH INDEX TRACKING ===
	pub fn has_next(&self) -> bool {
		return self.delegate.hasNext();
	}

	pub fn next(&mut self) -> T {
		let result: T = self.delegate.next();
		// After next(), previousIndex() points to the element we just read
		self.current_index = self.delegate.previousIndex();
		return result;
	}

	pub fn has_previous(&self) -> bool {
		return self.delegate.hasPrevious();
	}

	pub fn previous(&mut self) -> T {
		let result: T = self.delegate.previous();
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

	pub fn set(&self, element: T) {
		self.delegate.set(element);
	// Current index doesn't change when replacing an element
	}

	pub fn add(&mut self, element: T) {
		self.delegate.add(element);
		// After add(), the added element becomes the current element
		self.current_index = self.delegate.previousIndex();
	}
}

impl<T> java::util::ListIterator for IndexTrackingIterator<T> {}

impl<T> java::util::Iterator for IndexTrackingIterator<T> {}