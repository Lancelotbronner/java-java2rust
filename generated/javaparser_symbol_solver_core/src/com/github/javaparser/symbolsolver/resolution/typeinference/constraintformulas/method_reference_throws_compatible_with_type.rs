use crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraintformulas::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::ast::expr::method_reference_expr::MethodReferenceExpr;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula;

/// The checked exceptions thrown by the referenced method are declared by the throws clause of the function type
/// derived from T.
/// @author Federico Tomassetti
pub trait MethodReferenceThrowsCompatibleWithType: ConstraintFormula {
	fn equals(&self, o: &Object) -> bool;
	fn hash_code(&self) -> i32;
	fn to_string(&self) -> String;
}

pub struct MethodReferenceThrowsCompatibleWithType {
	base: ConstraintFormula,
	method_reference: MethodReferenceExpr,
	t: ResolvedType,
}

impl ConstraintFormula for MethodReferenceThrowsCompatibleWithType {
	fn reduce(&self, current_bound_set: &BoundSet) -> ReductionResult {
		return Err(UnsupportedOperationException::new());
	}
}

impl MethodReferenceThrowsCompatibleWithType for MethodReferenceThrowsCompatibleWithType {
	fn equals(&self, o: &Object) -> bool {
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
	fn to_string(&self) -> String { "MethodReferenceThrowsCompatibleWithType{" + "methodReference=" + self.method_reference + ", T=" + self.T + '}' }
}