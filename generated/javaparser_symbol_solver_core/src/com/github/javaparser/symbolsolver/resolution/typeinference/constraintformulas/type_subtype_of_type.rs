use crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::isProperType;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::null_type::NullType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_intersection_type::ResolvedIntersectionType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::bounds::subtype_of_bound::SubtypeOfBound;

/// A reference type S is a subtype of a reference type T
/// @author Federico Tomassetti
pub trait TypeSubtypeOfType: crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula {
	fn equals(&self, o: &java::lang::Object) -> bool;
	fn hash_code(&self) -> i32;
	fn to_string(&self) -> java::lang::String;
}

pub struct TypeSubtypeOfType {
	base: crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula,
	s: javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
	t: javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula for TypeSubtypeOfType {
	fn reduce(&self, current_bound_set: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ReductionResult {
		if crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_proper_type(self.S)? && crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_proper_type(self.T)? {
			if self.T.is_assignable_by(self.S) {
				return ReductionResult::true_result();
			}
			return ReductionResult::false_result();
		}
		if java::lang::instance_of::<NullType>(self.S) {
			return ReductionResult::true_result();
		}
		if java::lang::instance_of::<NullType>(self.T) {
			return ReductionResult::false_result();
		}
		if self.S.is_inference_variable() {
			return ReductionResult::one_bound(SubtypeOfBound::new(self.S, self.T));
		}
		if self.T.is_inference_variable() {
			return ReductionResult::one_bound(SubtypeOfBound::new(self.S, self.T));
		}
		if self.T.is_type_variable() {
			if java::lang::instance_of::<ResolvedIntersectionType>(self.S) {
				return Err(UnsupportedOperationException::new());
			}
			if self.T.as_type_variable()?.as_type_parameter().has_lower_bound() {
				return ReductionResult::one_constraint(TypeSubtypeOfType::new(self.type_solver, self.S, &self.T.as_type_variable()?.as_type_parameter().get_lower_bound()?));
			}
			return ReductionResult::false_result();
		}
		return Err(UnsupportedOperationException::new("S = " + self.S + ", T = " + self.T));
	}
}

impl crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraintformulas::type_subtype_of_type::TypeSubtypeOfType for TypeSubtypeOfType {
	fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: TypeSubtypeOfType = o as TypeSubtypeOfType;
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
	fn to_string(&self) -> java::lang::String { "TypeSubtypeOfType{" + "S=" + self.S + ", T=" + self.T + '}' }
}

impl TypeSubtypeOfType {
	pub fn new(type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver, s: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, t: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraintformulas::type_subtype_of_type::TypeSubtypeOfType {
		let mut self_ = TypeSubtypeOfType {
			base: crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula::new(),
			s: null,
			t: null,
			type_solver: null,
		};

		self_.typeSolver = type_solver;
		self_.S = s;
		self_.T = t;
		self_
	}
}