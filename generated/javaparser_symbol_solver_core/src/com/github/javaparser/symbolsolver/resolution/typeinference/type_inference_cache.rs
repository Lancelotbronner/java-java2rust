use crate::com::github::javaparser::symbolsolver::resolution::typeinference::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util::*;

/// @author Federico Tomassetti
pub struct TypeInferenceCache;

impl TypeInferenceCache {
	pub fn add_record(type_solver: &TypeSolver, lambda_expr: &LambdaExpr, param_name: &String, r#type: &ResolvedType) {
		if !crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_inference_cache::typeForLambdaParameters.containsKey(type_solver) {
			crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_inference_cache::typeForLambdaParameters.put(type_solver, IdentityHashMap::new());
		}
		if !crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_inference_cache::typeForLambdaParameters.get(type_solver).containsKey(lambda_expr) {
			crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_inference_cache::typeForLambdaParameters.get(type_solver).put(lambda_expr, HashMap::new());
		}
		crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_inference_cache::typeForLambdaParameters.get(type_solver).get(lambda_expr).put(param_name, r#type);
	}

	pub fn retrieve(type_solver: &TypeSolver, lambda_expr: &LambdaExpr, param_name: &String) -> Optional {
		if !crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_inference_cache::typeForLambdaParameters.containsKey(type_solver) {
			return Optional::empty();
		}
		if !crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_inference_cache::typeForLambdaParameters.get(type_solver).containsKey(lambda_expr) {
			return Optional::empty();
		}
		if !crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_inference_cache::typeForLambdaParameters.get(type_solver).get(lambda_expr).containsKey(param_name) {
			return Optional::empty();
		}
		return Optional::of(&crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_inference_cache::typeForLambdaParameters.get(type_solver).get(lambda_expr).get(param_name));
	}

	pub fn record_inference_variables(type_solver: &TypeSolver, lambda_expr: &LambdaExpr, _inference_variables: &List) {
		if !crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_inference_cache::inferenceVariables.containsKey(type_solver) {
			crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_inference_cache::inferenceVariables.put(type_solver, IdentityHashMap::new());
		}
		crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_inference_cache::inferenceVariables.get(type_solver).put(lambda_expr, _inference_variables);
	}

	pub fn retrieve_inference_variables(type_solver: &TypeSolver, lambda_expr: &LambdaExpr) -> Optional {
		if !crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_inference_cache::inferenceVariables.containsKey(type_solver) {
			return Optional::empty();
		}
		if !crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_inference_cache::inferenceVariables.get(type_solver).containsKey(lambda_expr) {
			return Optional::empty();
		}
		return Optional::of(&crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_inference_cache::inferenceVariables.get(type_solver).get(lambda_expr));
	}
}

static typeForLambdaParameters: Map = HashMap::new();

static inferenceVariables: Map = HashMap::new();