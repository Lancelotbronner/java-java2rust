use crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use java::util;
use java::util::stream::Collectors;

/// An intersection type is defined in java as list of types separates by ampersands.
/// @author Federico Tomassetti
pub struct ResolvedIntersectionType {
	elements: java::util::List,
}

impl ResolvedIntersectionType {
	pub fn new(elements: &java::util::Collection) /* thrown(java.lang.IllegalArgumentException) */ -> crate::com::github::javaparser::resolution::types::resolved_intersection_type::ResolvedIntersectionType {
		let mut self_ = ResolvedIntersectionType {
			elements: null,
		};

		if elements.size() < 2 {
			return Err(IllegalArgumentException::new("An intersection type should have at least two elements. This has " + elements.size()));
		}
		self_.elements = LinkedList::new(elements);
		self_
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: ResolvedIntersectionType = o as ResolvedIntersectionType;
		return HashSet::new(self.elements).equals(HashSet::new(that.elements));
	}

	pub fn hash_code(&self) -> i32 {
		return HashSet::new(self.elements).hashCode();
	}

	pub fn describe(&self) -> java::lang::String {
		return String::join(" & ", &self.elements.stream().map(ResolvedType::describe).collect(&Collectors::toList()));
	}

	pub fn is_assignable_by(&self, other: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		return self.elements.stream().allMatch(|e| e.is_assignable_by(other));
	}

	pub fn replace_type_variables(&self, tp: &crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration, replaced: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType, inferred_types: &java::util::Map) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let elements_replaced: List = self.elements.stream().map(|e| e.replace_type_variables(tp, replaced, inferred_types)).collect(&Collectors::toList());
		if elements_replaced.equals(self.elements) {
			return self;
		}
		return ResolvedIntersectionType::new(elements_replaced);
	}

	/*
	     * Returns the list of the resolved types
	     */
	pub fn get_elements(&self) -> java::util::List {
		return self.elements;
	}
}

impl crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType for ResolvedIntersectionType {}