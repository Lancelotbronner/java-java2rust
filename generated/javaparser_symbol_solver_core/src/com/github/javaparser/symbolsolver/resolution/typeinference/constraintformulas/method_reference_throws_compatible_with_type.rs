use javaparser_core::com::github::javaparser::ast::expr::method_reference_expr::MethodReferenceExpr;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula;

/// The checked exceptions thrown by the referenced method are declared by the throws clause of the function type
/// derived from T.
/// @author Federico Tomassetti
pub trait MethodReferenceThrowsCompatibleWithType: crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula {
	fn equals(&self, o: &java::lang::Object) -> bool;
	fn hash_code(&self) -> i32;
	fn to_string(&self) -> java::lang::String;
}

pub struct MethodReferenceThrowsCompatibleWithType {
	base: crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula,
	method_reference: javaparser_core::com::github::javaparser::ast::expr::method_reference_expr::MethodReferenceExpr,
	t: javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
}

impl crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula for MethodReferenceThrowsCompatibleWithType {
	fn reduce(&self, current_bound_set: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ReductionResult {
		return Err(UnsupportedOperationException::new());
	}
}

impl crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraintformulas::method_reference_throws_compatible_with_type::MethodReferenceThrowsCompatibleWithType for MethodReferenceThrowsCompatibleWithType {
	fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: MethodReferenceThrowsCompatibleWithType = o as MethodReferenceThrowsCompatibleWithType;
		if !self.method_reference.equals(that.methodReference) {
			return false;
		}
		return self.T.equals(that.T);
	}
	fn hash_code(&self) -> i32 {
		let mut result: i32 = self.method_reference.hash_code();
		result = 31 * result + self.T.hashCode();
		return result;
	}
	fn to_string(&self) -> java::lang::String { "MethodReferenceThrowsCompatibleWithType{" + "methodReference=" + self.method_reference + ", T=" + self.T + '}' }
}