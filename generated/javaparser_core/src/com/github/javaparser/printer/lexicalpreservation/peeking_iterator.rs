use java::util::List;
use java::util::ListIterator;
use java::util::NoSuchElementException;
use java::util::Objects;

/// Decorates an iterator to support one-element lookahead while iterating.
/// <p>
/// The decorator supports the removal operation, but an {@link IllegalStateException}
/// will be thrown if {@link #remove()}, {@link #add()}, {@link #set()}} is called directly after a call to
/// {@link #peek()} or {@link #element()}.
/// @param <E> the type of elements returned by this iterator.
/// @since 4.0
pub struct PeekingIterator<E> {
	iterator: java::util::ListIterator,
	exhausted: bool,
	slot_filled: bool,
	slot: E,
}

impl<E> PeekingIterator {
	/// Decorates the specified iterator to support one-element lookahead.
	/// <p>
	/// If the iterator is already a {@link PeekingIterator} it is returned directly.
	/// @param <E>  the element type
	/// @param iterator  the iterator to decorate
	/// @return a new peeking iterator
	/// @throws NullPointerException if the iterator is null
	pub fn peeking_iterator<E>(&self, iterator: &java::util::ListIterator) -> crate::com::github::javaparser::printer::lexicalpreservation::peeking_iterator::PeekingIterator {
		Objects::requireNonNull(iterator, "iterator");
		if java::lang::instance_of::<PeekingIterator<?>>(iterator) {
			/* final */ let it: PeekingIterator<E> = iterator as PeekingIterator<E>;
			return it;
		}
		return PeekingIterator::new(iterator);
	}

	pub fn new(iterator: &java::util::ListIterator) -> crate::com::github::javaparser::printer::lexicalpreservation::peeking_iterator::PeekingIterator {
		let mut self_ = PeekingIterator {
			iterator: null,
			exhausted: false,
			slot_filled: false,
			slot: null,
		};

		self_.iterator = iterator;
		self_
	}

	pub fn new(list: &java::util::List) -> crate::com::github::javaparser::printer::lexicalpreservation::peeking_iterator::PeekingIterator {
		let mut self_ = PeekingIterator {
			iterator: null,
			exhausted: false,
			slot_filled: false,
			slot: null,
		};

		self_.iterator = list.listIterator();
		self_
	}

	fn fill(&mut self) {
		if self.exhausted || self.slot_filled {
			return;
		}
		if self.iterator.hasNext() {
			self.slot = self.iterator.next();
			self.slot_filled = true;
		} else {
			self.exhausted = true;
			self.slot = null;
			self.slot_filled = false;
		}
	}

	pub fn has_next(&self) -> bool {
		if self.exhausted {
			return false;
		}
		return self.slot_filled || self.iterator.hasNext();
	}

	/// Returns the next element in iteration without advancing the underlying iterator.
	/// If the iterator is already exhausted, null will be returned.
	/// <p>
	/// Note: this method does not throw a {@link NoSuchElementException} if the iterator
	/// is already exhausted. If you want such a behavior, use {@link #element()} instead.
	/// <p>
	/// The rationale behind this is to follow the {@link java.util.Queue} interface
	/// which uses the same terminology.
	/// @return the next element from the iterator
	pub fn peek(&mut self) -> E {
		self.fill();
		return if self.exhausted { null } else { self.slot };
	}

	/// Returns the next element in iteration without advancing the underlying iterator.
	/// If the iterator is already exhausted, null will be returned.
	/// @return the next element from the iterator
	/// @throws NoSuchElementException if the iterator is already exhausted according to {@link #hasNext()}
	pub fn element(&mut self) -> E {
		self.fill();
		if self.exhausted {
			return Err(NoSuchElementException::new());
		}
		return self.slot;
	}

	pub fn next(&mut self) -> E {
		if !self.has_next() {
			return Err(NoSuchElementException::new());
		}
		/* final */ let x: E = if self.slot_filled { self.slot } else { self.iterator.next() };
		// reset the lookahead slot
		self.slot = null;
		self.slot_filled = false;
		return x;
	}

	/// {@inheritDoc}
	/// @throws IllegalStateException if {@link #peek()} or {@link #element()} has been called
	/// prior to the call to {@link #remove()}
	pub fn remove(&self) /* thrown(java.lang.IllegalStateException) */ {
		if self.slot_filled {
			return Err(IllegalStateException::new("peek() or element() called before remove()"));
		}
		self.iterator.remove();
	}

	pub fn has_previous(&self) -> bool {
		return self.iterator.hasPrevious();
	}

	pub fn previous(&self) -> E {
		return self.iterator.previous();
	}

	pub fn next_index(&self) -> i32 {
		return self.iterator.nextIndex();
	}

	/*
	     * Returns the index of the element that would be returned by the last call to next.
	     * Returns list size - 1 if the listiterator is at the end of the list.
	     * Returns -1 if the listiterator is at the beginning of the list.
	     */
	pub fn current_index(&self) -> i32 {
		if !self.has_previous() {
			return self.previous_index();
		}
		return self.next_index() - 1;
	}

	pub fn previous_index(&self) -> i32 {
		return self.iterator.previousIndex();
	}

	pub fn set(&self, e: E) /* thrown(java.lang.IllegalStateException) */ {
		if self.slot_filled {
			return Err(IllegalStateException::new("peek() or element() called before set()"));
		}
		self.iterator.set(e);
	}

	pub fn add(&self, e: E) /* thrown(java.lang.IllegalStateException) */ {
		if self.slot_filled {
			return Err(IllegalStateException::new("peek() or element() called before add()"));
		}
		self.iterator.add(e);
	}
}

impl<E> java::util::ListIterator for PeekingIterator<E> {}

impl<E> java::util::Iterator for PeekingIterator<E> {}

impl<E> crate::com::github::javaparser::printer::lexicalpreservation::lookahead_iterator::LookaheadIterator for PeekingIterator<E> {}