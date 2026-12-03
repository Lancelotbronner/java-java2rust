use java::util::Iterator;
use java::util::LinkedList;
use java::util::List;

struct TextElementIteratorsFactory;

impl TextElementIteratorsFactory {
	fn reverse_iterator(node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText, index: i32) -> java::util::Iterator {
		let text_element: TextElement = node_text.get_text_element(index);
		if java::lang::instance_of::<TokenTextElement>(text_element) {
			return Anon::new(text_element as TokenTextElement);
		}
		if java::lang::instance_of::<ChildTextElement>(text_element) {
			let child_text_element: ChildTextElement = text_element as ChildTextElement;
			let text_for_child: NodeText = child_text_element.get_node_text_for_wrapped_node();
			return crate::com::github::javaparser::printer::lexicalpreservation::text_element_iterators_factory::TextElementIteratorsFactory::reverse_iterator(text_for_child);
		}
		return Err(IllegalArgumentException::new());
	}

	pub fn reverse_iterator(node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText) -> java::util::Iterator {
		return crate::com::github::javaparser::printer::lexicalpreservation::text_element_iterators_factory::TextElementIteratorsFactory::partial_reverse_iterator(node_text, node_text.number_of_elements() - 1);
	}

	pub fn partial_reverse_iterator(node_text: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText, from_index: i32) -> java::util::Iterator {
		let elements: List = LinkedList::new();
		{
			let mut i: i32 = from_index;
			while i >= 0 {
				elements.add(&crate::com::github::javaparser::printer::lexicalpreservation::text_element_iterators_factory::TextElementIteratorsFactory::reverse_iterator(node_text, i)?);
				i -= 1;
			}
		}
		return ComposedIterator::new(elements);
	}
}

struct CascadingIterator<E> {
	next_provider: crate::com::github::javaparser::printer::lexicalpreservation::text_element_iterators_factory::Provider,
	current: java::util::Iterator,
	next: java::util::Iterator,
	last_returned_from_current: bool,
	last_returned_from_next: bool,
}

impl<E> CascadingIterator {
	pub fn new(current: &java::util::Iterator, next_provider: &crate::com::github::javaparser::printer::lexicalpreservation::text_element_iterators_factory::Provider) -> crate::com::github::javaparser::printer::lexicalpreservation::text_element_iterators_factory::CascadingIterator {
		let mut self_ = CascadingIterator {
			next_provider: null,
			current: null,
			next: null,
			last_returned_from_current: false,
			last_returned_from_next: false,
		};

		self_.nextProvider = next_provider;
		self_.current = current;
		self_
	}

	pub fn has_next(&mut self) -> bool {
		if self.current.hasNext() {
			return true;
		}
		if self.next == null {
			self.next = self.next_provider.provide();
		}
		return self.next.hasNext();
	}

	pub fn next(&mut self) -> E {
		if self.current.hasNext() {
			self.last_returned_from_current = true;
			self.last_returned_from_next = false;
			return self.current.next();
		}
		if self.next == null {
			self.next = self.next_provider.provide();
		}
		self.last_returned_from_current = false;
		self.last_returned_from_next = true;
		return self.next.next();
	}

	pub fn remove(&self) /* thrown(java.lang.IllegalArgumentException) */ {
		if self.last_returned_from_current {
			self.current.remove();
			return;
		}
		if self.last_returned_from_next {
			self.next.remove();
			return;
		}
		return Err(IllegalArgumentException::new());
	}
}

impl<E> java::util::Iterator for CascadingIterator<E> {}

trait Provider<E> {
	fn provide(&self) -> java::util::Iterator;
}

struct EmptyIterator<E>;

impl<E> EmptyIterator {
	pub fn has_next(&self) -> bool {
		return false;
	}

	pub fn next(&self) -> E {
		return Err(IllegalArgumentException::new());
	}
}

impl<E> java::util::Iterator for EmptyIterator<E> {}

struct SingleElementIterator<E> {
	element: E,
	returned: bool,
}

impl<E> SingleElementIterator {
	fn new(element: E) -> crate::com::github::javaparser::printer::lexicalpreservation::text_element_iterators_factory::SingleElementIterator {
		let mut self_ = SingleElementIterator {
			element: null,
			returned: false,
		};

		self_.element = element;
		self_
	}

	pub fn has_next(&self) -> bool {
		return !self.returned;
	}

	pub fn next(&mut self) -> E {
		self.returned = true;
		return self.element;
	}

	pub fn remove(&self) {}
}

impl<E> java::util::Iterator for SingleElementIterator<E> {}

struct ComposedIterator<E> {
	elements: java::util::List,
	curr_index: i32,
}

impl<E> ComposedIterator {
	fn new(elements: &java::util::List) -> crate::com::github::javaparser::printer::lexicalpreservation::text_element_iterators_factory::ComposedIterator {
		let mut self_ = ComposedIterator {
			elements: null,
			curr_index: 0,
		};

		self_.elements = elements;
		self_.curr_index = 0;
		self_
	}

	pub fn has_next(&mut self) -> bool {
		if self.curr_index >= self.elements.size() {
			return false;
		}
		if self.elements.get(self.curr_index).hasNext() {
			return true;
		}
		self.curr_index += 1;
		return self.has_next();
	}

	pub fn next(&mut self) -> E {
		if !self.has_next() {
			return Err(IllegalArgumentException::new());
		}
		return self.elements.get(self.curr_index).next();
	}

	pub fn remove(&self) {
		self.elements.get(self.curr_index).remove();
	}
}

impl<E> java::util::Iterator for ComposedIterator<E> {}

struct Anon;

impl Anon {
	pub fn remove(&self) {
		node_text.remove_element(index);
	}
}