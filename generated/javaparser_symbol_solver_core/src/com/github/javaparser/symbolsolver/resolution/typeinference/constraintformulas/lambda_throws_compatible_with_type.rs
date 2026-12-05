use crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraintformulas::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula;

/// The checked exceptions thrown by the body of the LambdaExpression are declared by the throws clause of the
/// function type derived from T.
/// @author Federico Tomassetti
pub trait LambdaThrowsCompatibleWithType: ConstraintFormula {
	fn equals(&self, o: &Object) -> bool;
	fn hash_code(&self) -> i32;
	fn to_string(&self) -> String;
}

pub struct LambdaThrowsCompatibleWithType {
	base: ConstraintFormula,
	lambda_expression: LambdaExpr,
	t: ResolvedType,
}

impl ConstraintFormula for LambdaThrowsCompatibleWithType {
	fn reduce(&self, current_bound_set: &BoundSet) -> ReductionResult {
		// Ej›. In addition, for all j (1 ≤ j ≤ n), the constraint reduces to the bound throws Ej.
		return Err(UnsupportedOperationException::new());
	}
}

impl LambdaThrowsCompatibleWithType for LambdaThrowsCompatibleWithType {
	fn equals(&self, o: &Object) -> bool {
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
	fn to_string(&self) -> String { "LambdaThrowsCompatibleWithType{" + "lambdaExpression=" + self.lambda_expression + ", T=" + self.T + '}' }
}