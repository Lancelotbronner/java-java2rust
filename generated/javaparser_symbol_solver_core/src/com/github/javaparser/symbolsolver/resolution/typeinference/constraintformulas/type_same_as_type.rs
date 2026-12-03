use crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::isProperType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::bounds::same_as_bound::SameAsBound;
use java::util::List;

/// A type S is the same as a type T (§4.3.4), or a type argument S is the same as type argument T
/// @author Federico Tomassetti
pub trait TypeSameAsType: crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula {
	fn equals(&self, o: &java::lang::Object) -> bool;
	fn hash_code(&self) -> i32;
	fn to_string(&self) -> java::lang::String;
}

pub struct TypeSameAsType {
	base: crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula,
	s: javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
	t: javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
}

impl crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula for TypeSameAsType {
	fn reduce(&self, current_bound_set: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ReductionResult {
		if !self.S.is_wildcard() && !self.T.is_wildcard() {
			if crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_proper_type(self.S)? && crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_proper_type(self.T)? {
				if self.S.equals(self.T) {
					return ReductionResult::true_result();
				}
				return ReductionResult::false_result();
			}
			if self.S.is_null() || self.T.is_null() {
				return ReductionResult::false_result();
			}
			if self.S.is_inference_variable() && !self.T.is_primitive() {
				return ReductionResult::one_bound(SameAsBound::new(self.S, self.T));
			}
			if self.T.is_inference_variable() && !self.S.is_primitive() {
				return ReductionResult::one_bound(SameAsBound::new(self.S, self.T));
			}
			if self.S.is_reference_type() && self.T.is_reference_type() && self.S.as_reference_type()?.to_raw_type().equals(&self.T.as_reference_type()?.to_raw_type()) {
				let mut res: ReductionResult = ReductionResult::empty();
				let Bs: List = self.S.as_reference_type()?.type_parameters_values();
				let As: List = self.T.as_reference_type()?.type_parameters_values();
				for i in 0..Bs.size() {
					res = res.with_constraint(TypeSameAsType::new(&Bs.get(i), &As.get(i)));
				}
				return res;
			}
			if self.S.is_array() && self.T.is_array() {
				return ReductionResult::one_constraint(TypeSameAsType::new(&self.S.as_array_type()?.get_component_type(), &self.T.as_array_type()?.get_component_type()));
			}
			return ReductionResult::false_result();
		}
		return Err(UnsupportedOperationException::new());
	}
}

impl crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraintformulas::type_same_as_type::TypeSameAsType for TypeSameAsType {
	fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: TypeSameAsType = o as TypeSameAsType;
		if !self.S.equals(that.S) {
			return false;
		}
		return self.T.equals(that.T);
	}
	fn hash_code(&self) -> i32 {
		let mut result: i32 = self.S.hashCode();
		result = 31 * result + self.T.hashCode();
		return result;
	}
	fn to_string(&self) -> java::lang::String { "TypeSameAsType{" + "S=" + self.S + ", T=" + self.T + '}' }
}

impl TypeSameAsType {
	pub fn new(s: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, t: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraintformulas::type_same_as_type::TypeSameAsType {
		let mut self_ = TypeSameAsType {
			base: crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula::new(),
			s: null,
			t: null,
		};

		self_.S = s;
		self_.T = t;
		self_
	}
}