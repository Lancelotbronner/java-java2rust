use crate::com::github::javaparser::resolution::declarations::ResolvedReferenceTypeDeclaration;
use java::util;
use java::util::stream::Collectors;

/// A union type is defined in java as list of types separates by pipes.
/// @author Federico Tomassetti
pub struct ResolvedUnionType {
	elements: Vec<com::github::javaparser::resolution::types::resolved_type::ResolvedType>,
}

impl ResolvedUnionType {
	pub fn new(elements: Vec<com::github::javaparser::resolution::types::resolved_type::ResolvedType>) /* thrown(java.lang.IllegalArgumentException) */ -> com::github::javaparser::resolution::types::resolved_union_type::ResolvedUnionType {
		if elements.size() < 2 {
			return Err(IllegalArgumentException::new(format!("An union type should have at least two elements. This has {a0 = elements.size()}")));
		}
		self.elements = LinkedList::new(elements);
	}

	pub fn get_common_ancestor(&self) -> /* Java */ java::util::Optional /**/ {
		let reduce: Optional<Vec<ResolvedReferenceType>> = self.elements.stream().map(ResolvedType::asReferenceType).map(|rt| rt.get_all_ancestors(ResolvedReferenceTypeDeclaration.breadthFirstFunc)).reduce(|a, b| {
			let common: ArrayList<ResolvedReferenceType> = ArrayList::new(a);
			common.retainAll(b);
			return common;
		});
		return reduce.orElse(ArrayList::new()).stream().findFirst();
	}

	pub fn equals(&self, o: ()) -> bool {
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

	pub fn is_assignable_by(&self, other: &com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		return self.elements.stream().allMatch(|e| e.is_assignable_by(other));
	}

	pub fn is_union_type(&self) -> bool {
		return true;
	}

	pub fn as_union_type(&self) -> com::github::javaparser::resolution::types::resolved_union_type::ResolvedUnionType {
		return self;
	}

	/*
	     * Returns the list of the resolved types
	     */
	pub fn get_elements(&self) -> Vec<com::github::javaparser::resolution::types::resolved_type::ResolvedType> {
		return self.elements;
	}
}

impl com::github::javaparser::resolution::types::resolved_type::ResolvedType for ResolvedUnionType {}