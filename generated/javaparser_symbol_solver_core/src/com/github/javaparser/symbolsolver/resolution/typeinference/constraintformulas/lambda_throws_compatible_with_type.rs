use javaparser_core::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula;

/// The checked exceptions thrown by the body of the LambdaExpression are declared by the throws clause of the
/// function type derived from T.
/// @author Federico Tomassetti
pub trait LambdaThrowsCompatibleWithType: crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula {
	fn equals(&self, o: &java::lang::Object) -> bool;
	fn hash_code(&self) -> i32;
	fn to_string(&self) -> java::lang::String;
}

pub struct LambdaThrowsCompatibleWithType {
	base: crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula,
	lambda_expression: javaparser_core::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr,
	t: javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
}

impl crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula for LambdaThrowsCompatibleWithType {
	fn reduce(&self, current_bound_set: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ReductionResult {
		// Ej›. In addition, for all j (1 ≤ j ≤ n), the constraint reduces to the bound throws Ej.
		return Err(UnsupportedOperationException::new());
	}
}

impl crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraintformulas::lambda_throws_compatible_with_type::LambdaThrowsCompatibleWithType for LambdaThrowsCompatibleWithType {
	fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: LambdaThrowsCompatibleWithType = o as LambdaThrowsCompatibleWithType;
		if !self.lambda_expression.equals(that.lambdaExpression) {
			return false;
		}
		return self.T.equals(that.T);
	}
	fn hash_code(&self) -> i32 {
		let mut result: i32 = self.lambda_expression.hash_code();
		result = 31 * result + self.T.hashCode();
		return result;
	}
	fn to_string(&self) -> java::lang::String { "LambdaThrowsCompatibleWithType{" + "lambdaExpression=" + self.lambda_expression + ", T=" + self.T + '}' }
}