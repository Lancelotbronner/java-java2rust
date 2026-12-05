use crate::com::github::javaparser::resolution::types::*;
use java::lang::*;
use crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use java::util::*;
use java::util::stream::Collectors;

/// A union type is defined in java as list of types separates by pipes.
/// @author Federico Tomassetti
pub struct ResolvedUnionType {
	elements: List,
}

impl ResolvedUnionType {
	pub fn new(elements: &List) /* thrown(java.lang.IllegalArgumentException) */ -> ResolvedUnionType {
		let mut self_ = ResolvedUnionType {
			elements: null,
		};

		if elements.size() < 2 {
			return Err(IllegalArgumentException::new("An union type should have at least two elements. This has " + elements.size()));
		}
		self_.elements = LinkedList::new(elements);
		self_
	}

	pub fn get_common_ancestor(&self) -> Optional {
		let reduce: Optional = self.elements.stream().map(ResolvedType::asReferenceType).map(|rt| rt.get_all_ancestors(ResolvedReferenceTypeDeclaration.breadthFirstFunc)).reduce(|a, b| {
			let common: ArrayList = ArrayList::new(a);
			common.retainAll(b);
			return common;
		});
		return reduce.orElse(ArrayList::new()).stream().findFirst();
	}

	pub fn equals(&self, o: &Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: ResolvedUnionType = o as ResolvedUnionType;
		return HashSet::new(self.elements).equals(HashSet::new(that.elements));
	}

	pub fn hash_code(&self) -> i32 {
		return HashSet::new(self.elements).hashCode();
	}

	pub fn describe(&self) -> String {
		return String::join(" | ", &self.elements.stream().map(ResolvedType::describe).collect(&Collectors::toList()));
	}

	pub fn is_assignable_by(&self, other: &ResolvedType) -> bool {
		return self.elements.stream().allMatch(|e| e.is_assignable_by(other));
	}

	pub fn is_union_type(&self) -> bool {
		return true;
	}

	pub fn as_union_type(&self) -> ResolvedUnionType {
		return self;
	}

	/*
	     * Returns the list of the resolved types
	     */
	pub fn get_elements(&self) -> List {
		return self.elements;
	}
}

impl ResolvedType for ResolvedUnionType {}