use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor;
use crate::com::github::javaparser::ast::visitor::visitable::Visitable;
use crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor;
use java::util;
use java::util::stream::Collectors;

/// A list that overrides the equals and hashcode calculation of the added nodes
/// by using another equals and hashcode visitor for those methods.
pub struct VisitorList<N> {
	inner_list: java::util::List,
	hashcode_visitor: crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor,
	equals_visitor: crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor,
}

impl<N> VisitorList {
	pub fn new(hashcode_visitor: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, equals_visitor: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor) -> crate::com::github::javaparser::utils::visitor_list::VisitorList {
		let mut self_ = VisitorList {
			inner_list: null,
			hashcode_visitor: null,
			equals_visitor: null,
		};

		self_.hashcodeVisitor = hashcode_visitor;
		self_.equalsVisitor = equals_visitor;
		self_.inner_list = ArrayList::new();
		self_
	}

	pub fn add(&self, elem: N) -> bool {
		return self.inner_list.add(EqualsHashcodeOverridingFacade::new(elem));
	}

	pub fn add(&self, index: i32, elem: N) {
		self.inner_list.add(index, EqualsHashcodeOverridingFacade::new(elem));
	}

	pub fn add_all(&self, col: &java::util::Collection) -> bool {
		let mut modified: bool = false;
		for elem in col {
			if self.add(elem) {
				modified = true;
			}
		}
		return modified;
	}

	pub fn add_all(&self, mut index: i32, col: &java::util::Collection) -> bool {
		if col.isEmpty() {
			return false;
		}
		for elem in col {
			if index == self.size() {
				self.add(elem);
			}else {self.add(index, elem);
			}
			index += 1;
		}
		return true;
	}

	pub fn clear(&self) {
		self.inner_list.clear();
	}

	pub fn contains(&self, elem: &java::lang::Object) -> bool {
		return self.inner_list.contains(EqualsHashcodeOverridingFacade::new(elem as N));
	}

	pub fn contains_all(&self, col: &java::util::Collection) -> bool {
		for elem in col {
			if !self.contains(elem) {
				return false;
			}
		}
		return true;
	}

	pub fn get(&self, index: i32) -> N {
		return self.inner_list.get(index).overridden;
	}

	pub fn index_of(&self, elem: &java::lang::Object) -> i32 {
		return self.inner_list.indexOf(EqualsHashcodeOverridingFacade::new(elem as N));
	}

	pub fn is_empty(&self) -> bool {
		return self.inner_list.isEmpty();
	}

	pub fn iterator(&self) -> java::util::Iterator {
		return Anon::new();
	}

	pub fn last_index_of(&self, elem: &java::lang::Object) -> i32 {
		return self.inner_list.lastIndexOf(EqualsHashcodeOverridingFacade::new(elem as N));
	}

	pub fn list_iterator(&self) -> java::util::ListIterator {
		return self.list_iterator(0);
	}

	pub fn list_iterator(&self, index: i32) -> java::util::ListIterator {
		return Anon_2::new();
	}

	pub fn remove(&self, elem: &java::lang::Object) -> bool {
		return self.inner_list.remove(EqualsHashcodeOverridingFacade::new(elem as N));
	}

	pub fn remove(&self, index: i32) -> N {
		return self.inner_list.remove(index).overridden;
	}

	pub fn remove_all(&self, col: &java::util::Collection) -> bool {
		let mut modified: bool = false;
		for elem in col {
			if self.remove(elem) {
				modified = true;
			}
		}
		return modified;
	}

	pub fn retain_all(&self, col: &java::util::Collection) -> bool {
		let old_size: i32 = self.size();
		self.clear();
		self.add_all(col as Collection);
		return self.size() != old_size;
	}

	pub fn set(&self, index: i32, elem: N) -> N {
		return self.inner_list.set(index, EqualsHashcodeOverridingFacade::new(elem as N)).overridden;
	}

	pub fn size(&self) -> i32 {
		return self.inner_list.size();
	}

	pub fn sub_list(&self, from_index: i32, to_index: i32) -> java::util::List {
		return Anon_3::new(self.hashcode_visitor, self.equals_visitor);
	}

	pub fn to_array(&self) -> &[java::lang::Object] {
		return self.inner_list.stream().map(|facade| facade.overridden).collect(&Collectors::toList()).toArray();
	}

	pub fn to_array<T>(&self, arr: &[T]) -> &[T] {
		return self.inner_list.stream().map(|facade| facade.overridden).collect(&Collectors::toList()).toArray(arr);
	}

	pub fn to_string(&self) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new("[");
		if self.size() == 0 {
			return sb.append("]").toString();
		}
		for facade in self.inner_list {
			sb.append(facade.overridden.to_string()? + ", ");
		}
		return sb.replace(sb.length() - 2, &sb.length(), "]").toString();
	}
}

impl<N> java::util::List for VisitorList<N> {}

impl<N> java::util::SequencedCollection for VisitorList<N> {}

impl<N> java::util::Collection for VisitorList<N> {}

impl<N> java::lang::Iterable for VisitorList<N> {}

struct Anon;

impl Anon {
	pub fn has_next(&self) -> bool {
		return itr.hasNext();
	}

	pub fn next(&self) -> N {
		return itr.next().overridden;
	}

	pub fn remove(&self) {
		itr.remove();
	}
}

struct Anon_2;

impl Anon_2 {
	pub fn has_next(&self) -> bool {
		return itr.hasNext();
	}

	pub fn next(&self) -> N {
		return itr.next().overridden;
	}

	pub fn remove(&self) {
		itr.remove();
	}

	pub fn add(&self, elem: N) {
		itr.add(EqualsHashcodeOverridingFacade::new(elem as N));
	}

	pub fn has_previous(&self) -> bool {
		return itr.hasPrevious();
	}

	pub fn next_index(&self) -> i32 {
		return itr.nextIndex();
	}

	pub fn previous(&self) -> N {
		return itr.previous().overridden;
	}

	pub fn previous_index(&self) -> i32 {
		return itr.previousIndex();
	}

	pub fn set(&self, elem: N) {
		itr.set(EqualsHashcodeOverridingFacade::new(elem as N));
	}
}

struct Anon_3;


struct EqualsHashcodeOverridingFacade {
	overridden: N,
}

impl EqualsHashcodeOverridingFacade {
	fn new(overridden: N) -> crate::com::github::javaparser::utils::visitor_list::EqualsHashcodeOverridingFacade {
		let mut self_ = EqualsHashcodeOverridingFacade {
			overridden: null,
		};

		self_.overridden = overridden;
		self_
	}

	pub fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R {
		return Err(AssertionError::new());
	}

	pub fn accept<A>(&self, v: &crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor, arg: A) /* thrown(java.lang.AssertionError) */ {
		return Err(AssertionError::new());
	}

	pub fn hash_code(&self) -> i32 {
		return self.overridden.accept(hashcode_visitor, null);
	}

	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		if obj == null || !(java::lang::instance_of::<EqualsHashcodeOverridingFacade>(obj)) {
			return false;
		}
		return self.overridden.accept(equals_visitor, (obj as EqualsHashcodeOverridingFacade).overridden);
	}
}

impl crate::com::github::javaparser::ast::visitor::visitable::Visitable for EqualsHashcodeOverridingFacade {}