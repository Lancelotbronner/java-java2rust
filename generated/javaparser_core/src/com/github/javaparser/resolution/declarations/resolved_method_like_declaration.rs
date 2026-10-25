use crate::com::github::javaparser::resolution::types::ResolvedType;
use java::util::ArrayList;
use java::util::Collections;
use java::util::List;
use java::util::Optional;

/// This is a common interface for MethodDeclaration and ConstructorDeclaration.
/// @author Federico Tomassetti
pub trait ResolvedMethodLikeDeclaration: com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration, com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable, com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier {
	/// The package name of the declaring type.
	fn get_package_name(&self) -> String {
		return self.declaring_type().get_package_name();
	}

	/// The class(es) wrapping the declaring type.
	fn get_class_name(&self) -> String {
		return self.declaring_type().get_class_name();
	}

	/// The qualified name of the method composed by the qualfied name of the declaring type
	/// followed by a dot and the name of the method.
	fn get_qualified_name(&self) -> String {
		return format!("{a0 = self.declaring_type().get_qualified_name()}.{a1 = self.get_name()}");
	}

	/// The signature of the method.
	fn get_signature(&self) -> String {
		let sb: StringBuilder = StringBuilder::new();
		sb.append(&self.get_name());
		sb.append("(");
		for i in 0..self.get_number_of_params() {
			if i != 0 {
				sb.append(", ");
			}
			sb.append(&self.get_param(i).describe_type());
		}
		sb.append(")");
		return sb.toString();
	}

	/// The qualified signature of the method. It is composed by the qualified name of the declaring type
	/// followed by the signature of the method.
	fn get_qualified_signature(&self) -> String {
		return format!("{a0 = self.declaring_type().get_id()}.{a1 = self.get_signature()}");
	}

	/// The type in which the method is declared.
	fn declaring_type(&self) -> com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;

	/// Number of params.
	fn get_number_of_params(&self) -> i32;

	/// Get the ParameterDeclaration at the corresponding position or throw IllegalArgumentException.
	fn get_param(&self, i: i32) -> com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration;

	/// Utility method to get the last ParameterDeclaration. It throws UnsupportedOperationException if the method
	/// has no parameters.
	/// The last parameter can be variadic and sometimes it needs to be handled in a special way.
	fn get_last_param(&self) -> com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration {
		if self.get_number_of_params() == 0 {
			return Err(UnsupportedOperationException::new("This method has no typeParametersValues, therefore it has no a last parameter"));
		}
		return self.get_param(self.get_number_of_params() - 1);
	}

	/*
	     * Returns the list of formal parameter types
	     */
	fn formal_parameter_types(&self) -> Vec<com::github::javaparser::resolution::types::resolved_type::ResolvedType> {
		if self.get_number_of_params() == 0 {
			return Collections::emptyList();
		}
		let types: Vec<ResolvedType> = ArrayList::new();
		for i in 0..self.get_number_of_params() {
			types.add(&self.get_param(i).get_type());
		}
		return types;
	}

	/// Has the method or construcor a variadic parameter?
	/// Note that when a method has a variadic parameter it should have an array type.
	fn has_variadic_parameter(&self) -> bool {
		if self.get_number_of_params() == 0 {
			return false;
		}
		return self.get_param(self.get_number_of_params() - 1).is_variadic();
	}

	fn find_type_parameter(&self, name: String) -> /* Java */ java::util::Optional /**/ {
		for tp in self.get_type_parameters() {
			if tp.get_name().equals(name) {
				return Optional::of(tp);
			}
		}
		return self.declaring_type().find_type_parameter(name);
	}

	/// Number of exceptions listed in the throws clause.
	fn get_number_of_specified_exceptions(&self) -> i32;

	/// Type of the corresponding entry in the throws clause.
	/// @throws IllegalArgumentException if the index is negative or it is equal or greater than the value returned by
	/// getNumberOfSpecifiedExceptions
	/// @throws UnsupportedOperationException for those types of methods of constructor that do not declare exceptions
	fn get_specified_exception(&self, index: i32) -> com::github::javaparser::resolution::types::resolved_type::ResolvedType;

	fn get_specified_exceptions(&self) -> Vec<com::github::javaparser::resolution::types::resolved_type::ResolvedType> {
		if self.get_number_of_specified_exceptions() == 0 {
			return Collections::emptyList();
		}
		let exceptions: Vec<ResolvedType> = ArrayList::new();
		for i in 0..self.get_number_of_specified_exceptions() {
			exceptions.add(&self.get_specified_exception(i));
		}
		return exceptions;
	}
}