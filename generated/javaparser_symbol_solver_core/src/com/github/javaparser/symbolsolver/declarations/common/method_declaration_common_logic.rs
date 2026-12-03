use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::logic::inference_context::InferenceContext;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type_variable::ResolvedTypeVariable;
use java::util::ArrayList;
use java::util::List;
use java::util::Optional;

/// @author Federico Tomassetti
pub struct MethodDeclarationCommonLogic {
	method_declaration: javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl MethodDeclarationCommonLogic {
	pub fn new(method_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::declarations::common::method_declaration_common_logic::MethodDeclarationCommonLogic {
		let mut self_ = MethodDeclarationCommonLogic {
			method_declaration: null,
			type_solver: null,
		};

		self_.methodDeclaration = method_declaration;
		self_.typeSolver = type_solver;
		self_
	}

	pub fn resolve_type_variables(&self, context: &javaparser_core::com::github::javaparser::resolution::context::Context, parameter_types: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage {
		let mut return_type: ResolvedType = self.replace_type_params(&self.method_declaration.get_return_type(), context);
		let params: List = ArrayList::new();
		for i in 0..self.method_declaration.get_number_of_params() {
			let replaced: ResolvedType = self.replace_type_params(&self.method_declaration.get_param(i).get_type(), context);
			params.add(replaced);
		}
		// We now look at the type parameter for the method which we can derive from the parameter types
		// and then we replace them in the return type
		// Map<TypeParameterDeclaration, Type> determinedTypeParameters = new HashMap<>();
		let inference_context: InferenceContext = InferenceContext::new(self.type_solver);
		for i in 0..self.method_declaration.get_number_of_params() {
			let formal_param_decl: ResolvedParameterDeclaration = self.method_declaration.get_param(i);
			let mut formal_param_type: ResolvedType = formal_param_decl.get_type();
			// Don't continue if a vararg parameter is reached and there are no arguments left
			if formal_param_decl.is_variadic() && parameter_types.size() < self.method_declaration.get_number_of_params() {
				break;
			}
			let actual_param_type: ResolvedType = parameter_types.get(i);
			if formal_param_decl.is_variadic() && !actual_param_type.is_array() {
				formal_param_type = formal_param_type.as_array_type()?.get_component_type();
			}
			inference_context.add_pair(formal_param_type, actual_param_type)?;
		}
		return_type = inference_context.resolve(&inference_context.add_single(return_type)?)?;
		return MethodUsage::new(self.method_declaration, params, return_type);
	}

	fn replace_type_params(&self, r#type: &mut javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, context: &javaparser_core::com::github::javaparser::resolution::context::Context) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if r#type.is_type_variable() {
			let type_parameter: ResolvedTypeParameterDeclaration = r#type.as_type_parameter()?;
			if type_parameter.declared_on_type() {
				let type_param: Optional = self.type_param_by_name(&type_parameter.get_name(), context);
				if type_param.isPresent() {
					r#type = type_param.get();
				}
			}
		}
		if r#type.is_reference_type() {
			r#type.as_reference_type()?.transform_type_parameters(|tp| self.replace_type_params(tp, context)?);
		}
		return r#type;
	}

	fn type_param_by_name(&self, name: &java::lang::String, context: &javaparser_core::com::github::javaparser::resolution::context::Context) -> java::util::Optional {
		return self.method_declaration.get_type_parameters().stream().filter(|tp| tp.get_name().equals(name)).map(|tp| self.to_type(tp)).findFirst();
	}

	fn to_type(&self, type_parameter_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return ResolvedTypeVariable::new(type_parameter_declaration);
	}
}