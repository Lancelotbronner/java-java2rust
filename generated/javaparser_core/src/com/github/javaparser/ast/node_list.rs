use crate::com::github::javaparser::has_parent_node::HasParentNode;
use crate::com::github::javaparser::ast::observer::ast_observer::AstObserver;
use crate::com::github::javaparser::ast::observer::observable::Observable;
use crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor;
use crate::com::github::javaparser::ast::visitor::visitable::Visitable;
use crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor;
use crate::com::github::javaparser::metamodel::internal_property::InternalProperty;
use java::util;
use java::util::function::Consumer;
use java::util::function::Predicate;
use java::util::function::UnaryOperator;
use java::util::stream::Collector;
use java::util::stream::Collectors;
use java::util::stream::Stream;

/// A list of nodes.
/// It usually has a parent node.
/// Unlike normal Nodes, this does not mean that it is a child of that parent.
/// Instead, this list will make every node it contains a child of its parent.
/// This way, a NodeList does not create an extra level inside the AST.
/// @param <N> the type of nodes contained.
pub struct NodeList<N> {
	inner_list: java::util::List,
	parent_node: crate::com::github::javaparser::ast::node::Node,
	observers: java::util::List,
}

impl<N> NodeList {
	pub fn new() -> crate::com::github::javaparser::ast::node_list::NodeList {
		let mut self_ = NodeList {
			inner_list: null,
			parent_node: null,
			observers: null,
		};

		self_.parent_node = null;
		self_
	}

	pub fn new(n: &java::util::Collection) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let mut self_ = NodeList {
			inner_list: null,
			parent_node: null,
			observers: null,
		};

		self_.add_all(n);
		self_
	}

	pub fn new(n: &[N]) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let mut self_ = NodeList {
			inner_list: null,
			parent_node: null,
			observers: null,
		};

		self_.add_all(&Arrays::asList(n));
		self_
	}

	pub fn add(&self, node: N) -> bool {
		self.notify_element_added(&self.inner_list.size(), node);
		self.own(node);
		return self.inner_list.add(node);
	}

	fn own(&self, node: N) {
		if node == null {
			return;
		}
		self.set_as_parent_node_of(node);
	}

	pub fn remove(&self, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		let index: i32 = self.inner_list.indexOf(node);
		if index != -1 {
			self.notify_element_removed(index, node);
			node.set_parent_node(null);
		}
		return self.inner_list.remove(node);
	}

	pub fn remove_first(&self) -> N {
		return self.remove(0);
	}

	pub fn remove_last(&self) -> N {
		return self.remove(self.inner_list.size() - 1);
	}

	pub fn node_list<X>(nodes: &[X]) -> crate::com::github::javaparser::ast::node_list::NodeList {
		/* final */ let node_list: NodeList<X> = NodeList::new();
		Collections::addAll(node_list, nodes);
		return node_list;
	}

	pub fn node_list<X>(nodes: &java::util::Collection) -> crate::com::github::javaparser::ast::node_list::NodeList {
		/* final */ let node_list: NodeList<X> = NodeList::new();
		node_list.add_all(nodes);
		return node_list;
	}

	pub fn node_list<X>(nodes: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::node_list::NodeList {
		/* final */ let node_list: NodeList<X> = NodeList::new();
		node_list.add_all(nodes);
		return node_list;
	}

	pub fn contains(&self, node: N) -> bool {
		return self.inner_list.contains(node);
	}

	pub fn size(&self) -> i32 {
		return self.inner_list.size();
	}

	pub fn get(&self, i: i32) -> N {
		return self.inner_list.get(i);
	}

	pub fn iterator(&self) -> java::util::Iterator {
		// Custom iterator required, to ensure that the relevant `notifyElement...` methods are called.
		return NodeListIterator::new(self.inner_list);
	}

	pub fn set(&self, index: i32, element: N) -> N {
		if index < 0 || index >= self.inner_list.size() {
			return Err(IllegalArgumentException::new("Illegal index. The index should be between 0 and " + self.inner_list.size() + " excluded. It is instead " + index));
		}
		if element == self.inner_list.get(index) {
			return element;
		}
		self.notify_element_replaced(index, element);
		self.inner_list.get(index).set_parent_node(null);
		self.set_as_parent_node_of(element);
		return self.inner_list.set(index, element);
	}

	pub fn remove(&self, index: i32) -> N {
		self.notify_element_removed(index, &self.inner_list.get(index));
		let remove: N = self.inner_list.remove(index);
		if remove != null {
			remove.set_parent_node(null);
		}
		return remove;
	}

	pub fn is_empty(&self) -> bool {
		return self.inner_list.isEmpty();
	}

	pub fn sort(&self, comparator: &java::util::Comparator) {
		self.inner_list.sort(comparator);
	}

	pub fn add_all(&self, other_list: &crate::com::github::javaparser::ast::node_list::NodeList) {
		for node in other_list {
			self.add(node);
		}
	}

	pub fn add(&self, index: i32, node: N) {
		self.notify_element_added(index, node);
		self.own(node);
		self.inner_list.add(index, node);
	}

	/// Inserts the node before all other nodes.
	pub fn add_first(&self, node: N) -> crate::com::github::javaparser::ast::node_list::NodeList {
		self.add(0, node);
		return self;
	}

	/// Inserts the node after all other nodes. (This is simply an alias for add.)
	pub fn add_last(&self, node: N) -> crate::com::github::javaparser::ast::node_list::NodeList {
		self.add(node);
		return self;
	}

	/// Inserts the node after afterThisNode.
	/// @throws IllegalArgumentException when afterThisNode is not in this list.
	pub fn add_after(&self, node: N, after_this_node: N) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let i: i32 = self.index_of(after_this_node);
		if i == -1 {
			return Err(IllegalArgumentException::new("Can't find node to insert after."));
		}
		self.add(i + 1, node);
		return self;
	}

	/// Inserts the node before beforeThisNode.
	/// @throws IllegalArgumentException when beforeThisNode is not in this list.
	pub fn add_before(&self, node: N, before_this_node: N) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let i: i32 = self.index_of(before_this_node);
		if i == -1 {
			return Err(IllegalArgumentException::new("Can't find node to insert before."));
		}
		self.add(i, node);
		return self;
	}

	/// @return the first node, or empty if the list is empty.
	pub fn get_first(&self) -> java::util::Optional {
		if self.is_empty() {
			return Optional::empty();
		}
		return Optional::of(&self.get(0));
	}

	/// @return the last node, or empty if the list is empty.
	pub fn get_last(&self) -> java::util::Optional {
		if self.is_empty() {
			return Optional::empty();
		}
		return Optional::of(&self.get(self.size() - 1));
	}

	pub fn get_parent_node(&self) -> java::util::Optional {
		return Optional::ofNullable(self.parent_node);
	}

	/// Sets the parentNode
	/// @param parentNode the parentNode
	/// @return this, the NodeList
	pub fn set_parent_node(&mut self, parent_node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::ast::node_list::NodeList {
		self.parentNode = parent_node;
		self.set_as_parent_node_of(self.inner_list);
		return self;
	}

	pub fn get_parent_node_for_children(&self) -> crate::com::github::javaparser::ast::node::Node {
		return self.parent_node;
	}

	pub fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R {
		return v.visit(self, arg);
	}

	pub fn accept<A>(&self, v: &crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor, arg: A) {
		v.visit(self, arg);
	}

	/// @see java.lang.Iterable#forEach(java.util.function.Consumer)
	pub fn for_each(&self, action: &java::util::function::Consumer) {
		self.inner_list.forEach(action);
	}

	/// @see java.util.List#contains(java.lang.Object)
	pub fn contains(&self, o: &java::lang::Object) -> bool {
		return self.inner_list.contains(o);
	}

	/// @see java.util.List#toArray()
	pub fn to_array(&self) -> &[java::lang::Object] {
		return self.inner_list.toArray();
	}

	/// @see java.util.List#toArray(java.lang.Object[])
	pub fn to_array<T>(&self, a: &[T]) -> &[T] {
		return self.inner_list.toArray(a);
	}

	/// @see java.util.List#remove(java.lang.Object)
	pub fn remove(&self, o: &java::lang::Object) -> bool {
		if java::lang::instance_of::<Node>(o) {
			return self.remove(o as Node);
		}
		return false;
	}

	/// @see java.util.List#containsAll(java.util.Collection)
	pub fn contains_all(&self, c: &java::util::Collection) -> bool {
		return self.inner_list.containsAll(c);
	}

	/// @see java.util.List#addAll(java.util.Collection)
	pub fn add_all(&self, c: &java::util::Collection) -> bool {
		c.forEach(self::add);
		return !c.isEmpty();
	}

	/// @see java.util.List#addAll(int, java.util.Collection)
	pub fn add_all(&self, mut index: i32, c: &java::util::Collection) -> bool {
		for e in c {
			self.add({ let index_ = index; index += 1; index_ }, e);
		}
		return !c.isEmpty();
	}

	/// @see java.util.List#removeAll(java.util.Collection)
	pub fn remove_all(&self, c: &java::util::Collection) -> bool {
		let mut changed: bool = false;
		for e in c {
			changed = self.remove(e) || changed;
		}
		return changed;
	}

	/// @see java.util.List#retainAll(java.util.Collection)
	pub fn retain_all(&self, c: &java::util::Collection) -> bool {
		let mut changed: bool = false;
		for e in self.stream().filter(|it| !c.contains(it)).toArray() {
			if !c.contains(e) {
				changed = self.remove(e) || changed;
			}
		}
		return changed;
	}

	/// @see java.util.List#replaceAll(java.util.function.UnaryOperator)
	pub fn replace_all(&self, operator: &java::util::function::UnaryOperator) {
		for i in 0..self.size() {
			self.set(i, &operator.apply(&self.get(i)))?;
		}
	}

	/// @see java.util.Collection#removeIf(java.util.function.Predicate)
	pub fn remove_if(&self, filter: &java::util::function::Predicate) -> bool {
		let mut changed: bool = false;
		for e in self.stream().filter(filter).toArray() {
			changed = self.remove(e) || changed;
		}
		return changed;
	}

	/// @see java.util.List#clear()
	pub fn clear(&self) {
		while !self.is_empty() {
			self.remove(0);
		}
	}

	/// @see java.util.List#equals(java.lang.Object)
	pub fn equals(&self, o: &java::lang::Object) -> bool {
		return self.inner_list.equals(o);
	}

	/// @see java.util.List#hashCode()
	pub fn hash_code(&self) -> i32 {
		return self.inner_list.hashCode();
	}

	/// @see java.util.List#indexOf(java.lang.Object)
	pub fn index_of(&self, o: &java::lang::Object) -> i32 {
		return self.inner_list.indexOf(o);
	}

	/// @see java.util.List#lastIndexOf(java.lang.Object)
	pub fn last_index_of(&self, o: &java::lang::Object) -> i32 {
		return self.inner_list.lastIndexOf(o);
	}

	/// @see java.util.List#listIterator()
	pub fn list_iterator(&self) -> java::util::ListIterator {
		// Custom iterator required, to ensure that the relevant `notifyElement...` methods are called.
		return NodeListIterator::new(self.inner_list);
	}

	/// @see java.util.List#listIterator(int)
	pub fn list_iterator(&self, index: i32) -> java::util::ListIterator {
		// Custom iterator required, to ensure that the relevant `notifyElement...` methods are called.
		return NodeListIterator::new(self.inner_list, index);
	}

	/// @see java.util.Collection#parallelStream()
	pub fn parallel_stream(&self) -> java::util::stream::Stream {
		return self.inner_list.parallelStream();
	}

	/// @see java.util.List#subList(int, int)
	pub fn sub_list(&self, from_index: i32, to_index: i32) -> java::util::List {
		return self.inner_list.subList(from_index, to_index);
	}

	/// @see java.util.List#spliterator()
	pub fn spliterator(&self) -> java::util::Spliterator {
		return self.inner_list.spliterator();
	}

	fn notify_element_added(&self, index: i32, node_added_or_removed: &crate::com::github::javaparser::ast::node::Node) {
		self.observers.forEach(|o| o.list_change(self, crate::com::github::javaparser::ast::observer::ast_observer::ListChangeType::Addition, index, node_added_or_removed));
	}

	fn notify_element_removed(&self, index: i32, node_added_or_removed: &crate::com::github::javaparser::ast::node::Node) {
		self.observers.forEach(|o| o.list_change(self, crate::com::github::javaparser::ast::observer::ast_observer::ListChangeType::Removal, index, node_added_or_removed));
	}

	fn notify_element_replaced(&self, index: i32, node_added_or_removed: &crate::com::github::javaparser::ast::node::Node) {
		self.observers.forEach(|o| o.list_replacement(self, index, &self.get(index), node_added_or_removed));
	}

	pub fn unregister(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		self.observers.remove(observer);
	}

	pub fn register(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) {
		if !self.observers.contains(observer) {
			self.observers.add(observer);
		}
	}

	pub fn is_registered(&self, observer: &crate::com::github::javaparser::ast::observer::ast_observer::AstObserver) -> bool {
		return self.observers.contains(observer);
	}

	/// Replaces the first node that is equal to "old" with "replacement".
	/// @return true if a replacement has happened.
	pub fn replace(&self, old: N, replacement: N) -> bool {
		let i: i32 = self.index_of(old);
		if i == -1 {
			return false;
		}
		self.set(i, replacement)?;
		return true;
	}

	/// @return the opposite of isEmpty()
	pub fn is_non_empty(&self) -> bool {
		return !self.is_empty();
	}

	pub fn if_non_empty(&self, consumer: &java::util::function::Consumer) {
		if self.is_non_empty() {
			consumer.accept(self);
		}
	}

	pub fn to_node_list<T>() -> java::util::stream::Collector {
		return Collector::of(NodeList::new, NodeList::add, |left, right| {
			left.add_all(right);
			return left;
		});
	}

	fn set_as_parent_node_of(&self, child_nodes: &java::util::List) {
		if child_nodes != null {
			for current in child_nodes {
				current.set_parent_node(&self.get_parent_node_for_children());
			}
		}
	}

	fn set_as_parent_node_of(&self, child_node: &crate::com::github::javaparser::ast::node::Node) {
		if child_node != null {
			child_node.set_parent_node(&self.get_parent_node_for_children());
		}
	}

	pub fn to_string(&self) -> java::lang::String {
		return self.inner_list.stream().map(Node::toString).collect(&Collectors::joining(", ", "[", "]"));
	}
}

impl<N> java::util::List for NodeList<N> {}

impl<N> java::util::SequencedCollection for NodeList<N> {}

impl<N> java::util::Collection for NodeList<N> {}

impl<N> java::lang::Iterable for NodeList<N> {}

impl<N> java::lang::Iterable for NodeList<N> {}

impl<N> crate::com::github::javaparser::has_parent_node::HasParentNode for NodeList<N> {}

impl<N> crate::com::github::javaparser::ast::observer::observable::Observable for NodeList<N> {}

impl<N> crate::com::github::javaparser::ast::visitor::visitable::Visitable for NodeList<N> {}

impl<N> crate::com::github::javaparser::ast::observer::observable::Observable for NodeList<N> {}

struct NodeListIterator {
	iterator: java::util::ListIterator,
	current: N,
}

impl NodeListIterator {
	pub fn new(list: &java::util::List) -> crate::com::github::javaparser::ast::node_list::NodeListIterator {
		let mut self_ = NodeListIterator {
			iterator: null,
			current: null,
		};

		self_.iterator = list.listIterator();
		self_
	}

	pub fn new(list: &java::util::List, index: i32) -> crate::com::github::javaparser::ast::node_list::NodeListIterator {
		let mut self_ = NodeListIterator {
			iterator: null,
			current: null,
		};

		self_.iterator = list.listIterator(index);
		self_
	}

	pub fn has_next(&self) -> bool {
		return self.iterator.hasNext();
	}

	pub fn next(&mut self) -> N {
		self.current = self.iterator.next();
		return self.current;
	}

	pub fn has_previous(&self) -> bool {
		return self.iterator.hasPrevious();
	}

	pub fn previous(&mut self) -> N {
		self.current = self.iterator.previous();
		return self.current;
	}

	pub fn next_index(&self) -> i32 {
		return self.iterator.nextIndex();
	}

	pub fn previous_index(&self) -> i32 {
		return self.iterator.previousIndex();
	}

	pub fn remove(&mut self) {
		let index: i32 = inner_list.indexOf(self.current);
		if index != -1 {
			self.notify_element_removed(index, self.current);
			self.current.set_parent_node(null);
		}
		self.iterator.remove();
	}

	pub fn set(&self, n: N) /* thrown(java.lang.IllegalArgumentException) */ {
		let index: i32 = inner_list.indexOf(self.current);
		if index < 0 || index >= inner_list.size() {
			return Err(IllegalArgumentException::new("Illegal index. The index should be between 0 and " + inner_list.size() + " excluded. It is instead " + index));
		}
		if n != inner_list.get(index) {
			self.notify_element_replaced(index, n);
			inner_list.get(index).set_parent_node(null);
			self.set_as_parent_node_of(n);
			self.iterator.set(n);
		}
	}

	pub fn add(&self, n: N) {
		self.notify_element_added(&inner_list.size(), n);
		self.own(n);
		self.iterator.add(n);
	}

	pub fn for_each_remaining(&self, action: &java::util::function::Consumer) {
		self.iterator.forEachRemaining(action);
	}
}

impl java::util::ListIterator for NodeListIterator {}

impl java::util::Iterator for NodeListIterator {}