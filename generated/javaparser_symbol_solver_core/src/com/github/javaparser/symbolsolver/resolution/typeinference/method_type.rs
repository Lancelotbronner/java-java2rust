use crate::com::github::javaparser::symbolsolver::resolution::typeinference::*;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util::List;

/// A MethodType is an ordered 4-tuple consisting of:
/// 1. type parameters: the declarations of any type parameters of the method member.
/// 2. argument types: a list of the types of the arguments to the method member.
/// 3. return type: the return type of the method member.
/// 4. throws clause: exception types declared in the throws clause of the method member.
/// See JLS 8.2
/// @author Federico Tomassetti
pub struct MethodType {
	type_parameters: List,
	formal_argument_types: List,
	return_type: ResolvedType,
	exception_types: List,
}

impl MethodType {
	pub fn from_method_usage(method_usage: &MethodUsage) -> MethodType {
		return MethodType::new(&method_usage.get_declaration().get_type_parameters(), &method_usage.get_param_types(), &method_usage.return_type(), &method_usage.exception_types());
	}

	pub fn new(type_parameters: &List, formal_argument_types: &List, return_type: &ResolvedType, exception_types: &List) -> MethodType {
		let mut self_ = MethodType {
			type_parameters: null,
			formal_argument_types: null,
			return_type: null,
			exception_types: null,
		};

		self_.typeParameters = type_parameters;
		self_.formalArgumentTypes = formal_argument_types;
		self_.returnType = return_type;
		self_.exceptionTypes = exception_types;
		self_
	}

	pub fn get_type_parameters(&self) -> List {
		return self.type_parameters;
	}

	pub fn get_formal_argument_types(&self) -> List {
		return self.formal_argument_types;
	}

	pub fn get_return_type(&self) -> ResolvedType {
		return self.return_type;
	}

	pub fn get_exception_types(&self) -> List {
		return self.exception_types;
	}
}