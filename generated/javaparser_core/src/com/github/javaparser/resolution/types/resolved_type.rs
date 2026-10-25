use crate::com::github::javaparser::resolution::Context;
use crate::com::github::javaparser::resolution::declarations::ResolvedTypeParameterDeclaration;
use java::util::Arrays;
use java::util::HashMap;
use java::util::List;
use java::util::Map;

/// <p>A resolved type. </p>
/// <ul>
/// <li>
/// It could be a primitive type or a reference type (enum, class, interface).
/// In the latter case, it could take type typeParametersValues (other {@code TypeUsages}).</p>
/// </li>
/// <li>
/// It could also be a {@code TypeVariable}, like in: {@code class A<B> {} } where {@code B} is a {@code TypeVariable}.
/// </li>
/// <li>
/// It could also be {@code Wildcard} Type, possibly with constraints.
/// </li>
/// <li>
/// It could also be a {@code TypeVariable}, like in: {@code class A<B> {}}.
/// </li>
/// </ul>
/// @author Federico Tomassetti
pub trait ResolvedType {
	// /
	// / Relation with other types
	// /
	/// @return true, if this type represent an array - otherwise false.
	fn is_array(&self) -> bool {
		return false;
	}

	/// @return The level of nesting that this type is present at.
	/// For example, int[][] would have an array level of 2, and int would have an array level of 0 (not an array).
	fn array_level(&self) -> i32 {
		if self.is_array() {
			return 1 + self.as_array_type()?.get_component_type().array_level()?;
		}
		return 0;
	}

	/// Is this a primitive type?
	fn is_primitive(&self) -> bool {
		return false;
	}

	/// Is this the null type?
	fn is_null(&self) -> bool {
		return false;
	}

	/// Is this a union type (as the ones used in multi catch clauses)?
	fn is_union_type(&self) -> bool {
		return false;
	}

	/// Is this a non primitive value?
	fn is_reference(&self) -> bool {
		return self.is_reference_type() || self.is_array() || self.is_type_variable() || self.is_null() || self.is_wildcard() || self.is_union_type();
	}

	/// Is this a lambda constraint type?
	fn is_constraint(&self) -> bool {
		return false;
	}

	/// Can this be seen as a ReferenceTypeUsage?
	/// In other words: is this a reference to a class, an interface or an enum?
	fn is_reference_type(&self) -> bool {
		return false;
	}

	fn is_void(&self) -> bool {
		return false;
	}

	fn is_type_variable(&self) -> bool {
		return false;
	}

	fn is_wildcard(&self) -> bool {
		return false;
	}

	fn is_inference_variable(&self) -> bool {
		return false;
	}

	// /
	// / Downcasting
	// /
	fn as_array_type(&self) -> com::github::javaparser::resolution::types::resolved_array_type::ResolvedArrayType {
		return Err(UnsupportedOperationException::new(&String::format("%s is not an Array", self)));
	}

	fn as_reference_type(&self) -> com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType {
		return Err(UnsupportedOperationException::new(&String::format("%s is not a Reference Type", self)));
	}

	fn as_type_parameter(&self) -> com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration {
		return Err(UnsupportedOperationException::new(&String::format("%s is not a Type parameter", self)));
	}

	fn as_type_variable(&self) -> com::github::javaparser::resolution::types::resolved_type_variable::ResolvedTypeVariable {
		return Err(UnsupportedOperationException::new(&String::format("%s is not a Type variable", self)));
	}

	fn as_primitive(&self) -> ResolvedPrimitiveType {
		return Err(UnsupportedOperationException::new(&String::format("%s is not a Primitive type", self)));
	}

	fn as_wildcard(&self) -> com::github::javaparser::resolution::types::resolved_wildcard::ResolvedWildcard {
		return Err(UnsupportedOperationException::new(&String::format("%s is not a Wildcard", self)));
	}

	fn as_constraint_type(&self) -> com::github::javaparser::resolution::types::resolved_lambda_constraint_type::ResolvedLambdaConstraintType {
		return Err(UnsupportedOperationException::new(&String::format("%s is not a constraint type", self)));
	}

	fn as_union_type(&self) -> com::github::javaparser::resolution::types::resolved_union_type::ResolvedUnionType {
		return Err(UnsupportedOperationException::new(&String::format("%s is not a union type", self)));
	}

	// /
	// / Naming
	// /
	fn describe(&self) -> String;

	// /
	// / TypeParameters
	// /
	/// Replace all variables referring to the given TypeParameter with the given value.
	/// By replacing these values I could also infer some type equivalence.
	/// Those would be collected in the given map.
	fn replace_type_variables(&self, tp: &com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration, replaced: &com::github::javaparser::resolution::types::resolved_type::ResolvedType, inferred_types: HashMap<com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration, com::github::javaparser::resolution::types::resolved_type::ResolvedType>) -> com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return self;
	}

	/// This is like ({@link #replaceTypeVariables(ResolvedTypeParameterDeclaration, ResolvedType, Map)} but ignores the inferred values.
	fn replace_type_variables(&self, tp: &com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration, replaced: &com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return self.replace_type_variables(tp, replaced, HashMap::new());
	}

	/// Does this type mention at all, directly or indirectly, the given type parameters?
	fn mention(&self, type_parameters: Vec<com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration>) -> bool {
		return Err(UnsupportedOperationException::new(&self.getClass().getCanonicalName()));
	}

	// /
	// / Assignability
	// /
	/// This method checks if ThisType t = new OtherType() would compile.
	fn is_assignable_by(&self, other: &com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool;

	/*
	     * Returns true if the ResolvedType is a numeric
	     */
	fn is_numeric_type(&self) -> bool {
		return Arrays::stream(&ResolvedPrimitiveType::get_numeric_primitive_types()).anyMatch(|rpt| rpt.is_assignable_by(self)?);
	}

	// /
	// / Erasure
	// /
	// Type erasure is a mapping from types (possibly including parameterized types and type variables) to types (that
	// / are never parameterized types or type variables). We write |T| for the erasure of type T. The erasure mapping
	// / is defined as follows:
	//
	// The erasure of a parameterized type (§4.5) G<T1,...,Tn> is |G|.
	//
	// The erasure of a nested type T.C is |T|.C.
	//
	// The erasure of an array type T[] is |T|[].
	//
	// The erasure of a type variable (§4.4) is the erasure of its leftmost bound.
	//
	// The erasure of every other type is the type itself.
	fn erasure(&self) -> com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return self;
	}

	/*
	     * Returns the resolved type for a type variable or the bounded resolved type or the type itself.
	     */
	fn solve_generic_types(&self, context: &com::github::javaparser::resolution::context::Context) -> com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return self;
	}

	fn to_descriptor(&self) -> String {
		return "";
	}
}