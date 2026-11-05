use javaparser_core::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util;

/// @author Federico Tomassetti
pub struct TypeInferenceCache;

impl TypeInferenceCache {
	pub fn add_record(type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver, lambda_expr: &javaparser_core::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr, param_name: &java::lang::String, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) {
		if !self.type_for_lambda_parameters.containsKey(type_solver) {
			self.type_for_lambda_parameters.put(type_solver, IdentityHashMap::new());
		}
		if !self.type_for_lambda_parameters.get(type_solver).containsKey(lambda_expr) {
			self.type_for_lambda_parameters.get(type_solver).put(lambda_expr, HashMap::new());
		}
		self.type_for_lambda_parameters.get(type_solver).get(lambda_expr).put(param_name, r#type);
	}

	pub fn retrieve(type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver, lambda_expr: &javaparser_core::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr, param_name: &java::lang::String) -> java::util::Optional {
		if !self.type_for_lambda_parameters.containsKey(type_solver) {
			return Optional::empty();
		}
		if !self.type_for_lambda_parameters.get(type_solver).containsKey(lambda_expr) {
			return Optional::empty();
		}
		if !self.type_for_lambda_parameters.get(type_solver).get(lambda_expr).containsKey(param_name) {
			return Optional::empty();
		}
		return Optional::of(&self.type_for_lambda_parameters.get(type_solver).get(lambda_expr).get(param_name));
	}

	pub fn record_inference_variables(type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver, lambda_expr: &javaparser_core::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr, _inference_variables: &java::util::List) {
		if !self.inference_variables.containsKey(type_solver) {
			self.inference_variables.put(type_solver, IdentityHashMap::new());
		}
		self.inference_variables.get(type_solver).put(lambda_expr, _inference_variables);
	}

	pub fn retrieve_inference_variables(type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver, lambda_expr: &javaparser_core::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr) -> java::util::Optional {
		if !self.inference_variables.containsKey(type_solver) {
			return Optional::empty();
		}
		if !self.inference_variables.get(type_solver).containsKey(lambda_expr) {
			return Optional::empty();
		}
		return Optional::of(&self.inference_variables.get(type_solver).get(lambda_expr));
	}
}

static typeForLambdaParameters: java::util::Map = HashMap::new();

static inferenceVariables: java::util::Map = HashMap::new();