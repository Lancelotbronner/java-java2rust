use crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::isCompatibleInALooseInvocationContext;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::isProperType;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula;
use crate::com::github::javaparser::symbolsolver::resolution::typesolvers::reflection_type_solver::ReflectionTypeSolver;

/// A type S is compatible in a loose invocation context with type T
/// @author Federico Tomassetti
pub trait TypeCompatibleWithType: crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula {
	fn equals(&self, o: &java::lang::Object) -> bool;
	fn hash_code(&self) -> i32;
	fn to_string(&self) -> java::lang::String;
}

pub struct TypeCompatibleWithType {
	base: crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula,
	s: javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
	t: javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula for TypeCompatibleWithType {
	fn reduce(&self, current_bound_set: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ReductionResult {
		if crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_proper_type(self.s)? && crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_proper_type(self.t)? {
			if crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_compatible_in_a_loose_invocation_context(self.s, self.t) {
				return ReductionResult::true_result();
			}
			return ReductionResult::false_result();
		}
		if self.s.is_primitive() {
			let type_solver: ReflectionTypeSolver = ReflectionTypeSolver::new();
			let s_first: ResolvedType = ReferenceTypeImpl::new(&type_solver.solve_type(&self.s.as_primitive()?.get_box_type_q_name())?);
			return ReductionResult::one_constraint(TypeCompatibleWithType::new(type_solver, s_first, self.t));
		}
		if self.t.is_primitive() {
			let type_solver: ReflectionTypeSolver = ReflectionTypeSolver::new();
			let t_first: ResolvedType = ReferenceTypeImpl::new(&type_solver.solve_type(&self.t.as_primitive()?.get_box_type_q_name())?);
			return ReductionResult::one_constraint(TypeSameAsType::new(self.s, t_first));
		}
		if self.t.is_reference_type() && self.t.as_reference_type()?.get_type_declaration().isPresent() && !self.t.as_reference_type()?.get_type_declaration().get().get_type_parameters().isEmpty() {
			// FIXME I really cannot understand what the specification means...
			// there exists a type of the form G<...> that is a supertype of S?
			let condition1: bool = self.t.is_assignable_by(self.s);
			// the raw type G is a supertype of S
			let G: ResolvedType = self.t.as_reference_type()?.to_raw_type();
			let condition2: bool = G.is_assignable_by(self.s);
			if !condition1 && condition2 {
				return ReductionResult::true_result();
			}
		// throw new UnsupportedOperationException();
		}
		if self.t.is_array() {
			return Err(UnsupportedOperationException::new());
		}
		return ReductionResult::empty().with_constraint(TypeSubtypeOfType::new(self.type_solver, self.s, self.t));
	}
}

impl crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraintformulas::type_compatible_with_type::TypeCompatibleWithType for TypeCompatibleWithType {
	fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: TypeCompatibleWithType = o as TypeCompatibleWithType;
		if !self.s.equals(that.s) {
			return false;
		}
		return self.t.equals(that.t);
	}
	fn hash_code(&self) -> i32 {
		let mut result: i32 = self.s.hashCode();
		result = 31 * result + self.t.hashCode();
		return result;
	}
	fn to_string(&self) -> java::lang::String { "TypeCompatibleWithType{" + "s=" + self.s + ", t=" + self.t + '}' }
}

impl TypeCompatibleWithType {
	pub fn new(type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver, s: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, t: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraintformulas::type_compatible_with_type::TypeCompatibleWithType {
		let mut self_ = TypeCompatibleWithType {
			base: crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula::new(),
			s: null,
			t: null,
			type_solver: null,
		};

		self_.typeSolver = type_solver;
		self_.s = s;
		self_.t = t;
		self_
	}
}