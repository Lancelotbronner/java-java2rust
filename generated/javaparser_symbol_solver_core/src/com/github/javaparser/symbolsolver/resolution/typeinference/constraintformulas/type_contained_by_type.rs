use crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraintformulas::*;
use java::lang::*;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::isProperType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula;

/// A type argument S is contained by a type argument T
/// @author Federico Tomassetti
pub trait TypeContainedByType: ConstraintFormula {
	fn equals(&self, o: &Object) -> bool;
	fn hash_code(&self) -> i32;
	fn to_string(&self) -> String;
}

pub struct TypeContainedByType {
	base: ConstraintFormula,
	s: ResolvedType,
	t: ResolvedType,
}

impl ConstraintFormula for TypeContainedByType {
	fn reduce(&self, current_bound_set: &BoundSet) -> ReductionResult {
		if crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_proper_type(self.T)? && !self.T.is_wildcard() {
			return Err(UnsupportedOperationException::new());
		}
		if self.T.is_wildcard() && !self.T.as_wildcard()?.is_bounded() {
			return ReductionResult::true_result();
		}
		if self.T.is_wildcard() && self.T.as_wildcard()?.is_extends() {
			return Err(UnsupportedOperationException::new());
		}
		if self.T.is_wildcard() && self.T.as_wildcard()?.is_super() {
			return Err(UnsupportedOperationException::new());
		}
		return Err(UnsupportedOperationException::new());
	}
}

impl TypeContainedByType for TypeContainedByType {
	fn equals(&self, o: &Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: TypeContainedByType = o as TypeContainedByType;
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
	fn to_string(&self) -> String { "TypeContainedByType{" + "S=" + self.S + ", T=" + self.T + '}' }
}