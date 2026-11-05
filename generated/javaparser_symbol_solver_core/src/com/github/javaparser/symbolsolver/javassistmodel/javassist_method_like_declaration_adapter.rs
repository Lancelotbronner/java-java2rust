use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_like_declaration::ResolvedMethodLikeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util;
use java::util::stream::Collectors;
// use javassist::CtBehavior;  // no such package in this run
// use javassist::bytecode::BadBytecode;  // no such package in this run
// use javassist::bytecode::ExceptionsAttribute;  // no such package in this run
// use javassist::bytecode::SignatureAttribute;  // no such package in this run

pub struct JavassistMethodLikeDeclarationAdapter {
	ct_behavior: /* Unsolved symbol : CtBehavior */ CtBehavior,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	declaration: javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_like_declaration::ResolvedMethodLikeDeclaration,
	method_signature: /* Unsolved symbol : SignatureAttribute.MethodSignature */ SignatureAttribute.MethodSignature,
}

impl JavassistMethodLikeDeclarationAdapter {
	pub fn get_number_of_params(&self) -> i32 {
		return self.method_signature.get_parameter_types().length;
	}

	pub fn get_param(&self, i: i32) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration {
		let mut variadic: bool = false;
		if (self.ct_behavior.get_modifiers() & javassist.Modifier.VARARGS) > 0 {
			variadic = i == (self.method_signature.get_parameter_types().length - 1);
		}
		let param_name: Optional = JavassistUtils::extract_parameter_name(self.ct_behavior, i);
		let r#type: ResolvedType = JavassistUtils::signature_type_to_type(self.method_signature.get_parameter_types()[i], self.type_solver, self.declaration);
		return JavassistParameterDeclaration::new(r#type, self.type_solver, variadic, &param_name.orElse(null));
	}

	pub fn get_type_parameters(&self) -> java::util::List {
		if self.ct_behavior.get_generic_signature() == null {
			return ArrayList::new();
		}
		return Arrays::stream(&self.method_signature.get_type_parameters()).map(|jas_tp| JavassistTypeParameter::new(jas_tp, self.declaration, self.type_solver)).collect(&Collectors::toList());
	}

	pub fn get_number_of_specified_exceptions(&self) -> i32 {
		let exceptions_attribute: ExceptionsAttribute = self.ct_behavior.get_method_info().get_exceptions_attribute();
		if exceptions_attribute == null {
			return 0;
		}
		let exceptions: [String; _] = exceptions_attribute.get_exceptions();
		return if exceptions == null { 0 } else { exceptions.length };
	}

	pub fn get_specified_exception(&self, index: i32) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if index < 0 {
			return Err(IllegalArgumentException::new(&String::format("index < 0: %d", index)));
		}
		let exceptions_attribute: ExceptionsAttribute = self.ct_behavior.get_method_info().get_exceptions_attribute();
		if exceptions_attribute == null {
			return Err(IllegalArgumentException::new(&String::format("No exception with index %d. Number of exceptions: 0", index)));
		}
		let exceptions: [String; _] = exceptions_attribute.get_exceptions();
		if exceptions == null || index >= exceptions.length {
			return Err(IllegalArgumentException::new(&String::format("No exception with index %d. Number of exceptions: %d", index, &self.get_number_of_specified_exceptions())));
		}
		let type_declaration: ResolvedReferenceTypeDeclaration = self.type_solver.solve_type(exceptions[index])?;
		return ReferenceTypeImpl::new(type_declaration, &Collections::emptyList());
	}

	pub fn get_return_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return JavassistUtils::signature_type_to_type(&self.method_signature.get_return_type(), self.type_solver, self.declaration);
	}
}