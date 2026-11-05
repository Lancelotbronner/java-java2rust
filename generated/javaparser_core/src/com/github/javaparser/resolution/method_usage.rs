use crate::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration;
use crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::ResolvedTypeParametersMap;
use crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parametrized::ResolvedTypeParametrized;
use java::util;

/// This is basically a MethodDeclaration with some TypeParameters defined.
/// The defined TypeParameters can comes from the Method itself or from the surrounding types.
/// @author Federico Tomassetti
pub struct MethodUsage {
	declaration: crate::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration,
	param_types: java::util::List,
	exception_types: java::util::List,
	return_type: crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
	type_parameters_map: crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::ResolvedTypeParametersMap,
}

impl MethodUsage {
	pub fn new(declaration: &crate::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration) -> crate::com::github::javaparser::resolution::method_usage::MethodUsage {
		let mut self_ = MethodUsage {
			declaration: null,
			param_types: null,
			exception_types: null,
			return_type: null,
			type_parameters_map: null,
		};

		self_.typeParametersMap = ResolvedTypeParametersMap::empty();
		self_.declaration = declaration;
		self_.param_types.addAll(&declaration.formal_parameter_types());
		self_.exception_types.addAll(&declaration.get_specified_exceptions());
		self_.return_type = declaration.get_return_type();
		self_
	}

	pub fn new(declaration: &crate::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration, param_types: &java::util::List, return_type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::resolution::method_usage::MethodUsage {
		let mut self_ = MethodUsage::new(declaration, param_types, return_type, &declaration.get_specified_exceptions(), &ResolvedTypeParametersMap::empty());
		self_
	}

	pub fn new(declaration: &crate::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration, param_types: &java::util::List, return_type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType, exception_types: &java::util::List) -> crate::com::github::javaparser::resolution::method_usage::MethodUsage {
		let mut self_ = MethodUsage::new(declaration, param_types, return_type, exception_types, &ResolvedTypeParametersMap::empty());
		self_
	}

	fn new(declaration: &crate::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration, param_types: &java::util::List, return_type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType, exception_types: &java::util::List, type_parameters_map: &crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::ResolvedTypeParametersMap) -> crate::com::github::javaparser::resolution::method_usage::MethodUsage {
		let mut self_ = MethodUsage {
			declaration: null,
			param_types: null,
			exception_types: null,
			return_type: null,
			type_parameters_map: null,
		};

		self_.declaration = declaration;
		self_.paramTypes = param_types;
		self_.returnType = return_type;
		self_.exceptionTypes = exception_types;
		self_.typeParametersMap = type_parameters_map;
		self_
	}

	pub fn to_string(&self) -> java::lang::String {
		return "MethodUsage{" + "declaration=" + self.declaration + ", paramTypes=" + self.param_types + '}';
	}

	pub fn get_declaration(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration {
		return self.declaration;
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.declaration.get_name();
	}

	pub fn declaring_type(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		return self.declaration.declaring_type();
	}

	pub fn return_type(&self) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return self.return_type;
	}

	pub fn get_param_types(&self) -> java::util::List {
		return self.param_types;
	}

	pub fn replace_param_type(&self, i: i32, replaced: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::resolution::method_usage::MethodUsage {
		if i < 0 || i >= self.get_no_params() {
			return Err(IllegalArgumentException::new());
		}
		if self.param_types.get(i) == replaced {
			return self;
		}
		let new_params: List = LinkedList::new(self.param_types);
		new_params.set(i, replaced);
		return MethodUsage::new(self.declaration, new_params, self.return_type, self.exception_types, self.type_parameters_map);
	}

	pub fn replace_exception_type(&self, i: i32, replaced: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::resolution::method_usage::MethodUsage {
		if i < 0 || i >= self.exception_types.size() {
			return Err(IllegalArgumentException::new());
		}
		if self.exception_types.get(i) == replaced {
			return self;
		}
		let new_types: List = LinkedList::new(self.exception_types);
		new_types.set(i, replaced);
		return MethodUsage::new(self.declaration, self.param_types, self.return_type, new_types, self.type_parameters_map);
	}

	pub fn replace_return_type(&self, return_type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::resolution::method_usage::MethodUsage {
		if return_type == self.returnType {
			return self;
		}
		return MethodUsage::new(self.declaration, self.param_types, return_type, self.exception_types, self.type_parameters_map);
	}

	/// Return the number of formal arguments accepted by this method.
	pub fn get_no_params(&self) -> i32 {
		return self.param_types.size();
	}

	/// Return the type of the formal argument at the given position.
	pub fn get_param_type(&self, i: i32) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return self.param_types.get(i);
	}

	pub fn replace_type_parameter(&self, type_parameter: &crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration, r#type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::resolution::method_usage::MethodUsage {
		if r#type == null {
			return Err(IllegalArgumentException::new());
		}
		// TODO if the method declaration has a type param with that name ignore this call
		let mut res: MethodUsage = MethodUsage::new(self.declaration, self.param_types, self.return_type, self.exception_types, &self.type_parameters_map.to_builder().set_value(type_parameter, r#type).build());
		let inferred_types: Map = HashMap::new();
		for i in 0..self.param_types.size() {
			let original_param_type: ResolvedType = self.param_types.get(i);
			let new_param_type: ResolvedType = original_param_type.replace_type_variables(type_parameter, r#type, inferred_types);
			res = res.replace_param_type(i, new_param_type)?;
		}
		for i in 0..self.exception_types.size() {
			let original_type: ResolvedType = self.exception_types.get(i);
			let new_type: ResolvedType = original_type.replace_type_variables(type_parameter, r#type, inferred_types);
			res = res.replace_exception_type(i, new_type)?;
		}
		let old_return_type: ResolvedType = res.returnType;
		let new_return_type: ResolvedType = old_return_type.replace_type_variables(type_parameter, r#type, inferred_types);
		res = res.replace_return_type(new_return_type);
		return res;
	}

	pub fn type_parameters_map(&self) -> crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::ResolvedTypeParametersMap {
		return self.type_parameters_map;
	}

	/// The qualified signature of the method. It is composed by the qualified name of the declaring type
	/// followed by the signature of the method.
	pub fn get_qualified_signature(&self) -> java::lang::String {
		return self.get_declaration().declaring_type().get_qualified_name() + "." + self.get_signature();
	}

	/// The signature of the method.
	pub fn get_signature(&self) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		sb.append(&self.get_name());
		sb.append("(");
		for i in 0..self.get_no_params() {
			if i != 0 {
				sb.append(", ");
			}
			let r#type: ResolvedType = self.get_param_type(i);
			if r#type.is_array() && self.get_declaration().get_param(i).is_variadic() {
				sb.append(&r#type.as_array_type()?.get_component_type().describe()).append("...");
			} else {
				sb.append(&r#type.describe());
			}
		}
		sb.append(")");
		return sb.toString();
	}

	/// The erased signature of the method.
	pub fn get_erased_signature(&self) -> java::lang::String {
		let sb: StringBuilder = StringBuilder::new();
		sb.append(&self.get_name());
		sb.append("(");
		for i in 0..self.get_no_params() {
			if i != 0 {
				sb.append(", ");
			}
			let r#type: ResolvedType = self.get_param_type(i).erasure();
			if r#type.is_array() && self.get_declaration().get_param(i).is_variadic() {
				sb.append(&r#type.as_array_type()?.get_component_type().describe()).append("...");
			} else {
				sb.append(&r#type.describe());
			}
		}
		sb.append(")");
		return sb.toString();
	}

	pub fn exception_types(&self) -> java::util::List {
		return self.exception_types;
	}

	/*
	     * Two methods or constructors, M and N, have the same signature if they have
	     * the same name, the same type parameters (if any) (§8.4.4), and, after
	     * adapting the formal parameter types of N to the the type parameters of M, the
	     * same formal parameter types.
	     * https://docs.oracle.com/javase/specs/jls/se8/html/jls-8.html
	     * This method returns an approximation of this rule.
	     */
	pub fn is_same_signature(&self, other_method_usage: &crate::com::github::javaparser::resolution::method_usage::MethodUsage) -> bool {
		return self.get_signature()?.equals(&other_method_usage.get_signature()?);
	}

	/*
	     * The signature of a method m1 is a subsignature of the signature of a method m2 if either:
	     * m2 has the same signature as m1, or
	     * the signature of m1 is the same as the erasure (§4.6) of the signature of m2.
	     */
	pub fn is_sub_signature(&self, other_method_usage: &crate::com::github::javaparser::resolution::method_usage::MethodUsage) -> bool {
		return self.get_erased_signature()?.equals(&other_method_usage.get_erased_signature()?);
	}

	/*
	     * A method declaration d1 with return type R1 is return-type-substitutable for another method d2 with return type R2 iff any of the following is true:
	     * If R1 is void then R2 is void.
	     * If R1 is a primitive type then R2 is identical to R1.
	     * If R1 is a reference type then one of the following is true:
	     * R1, adapted to the type parameters of d2 (§8.4.4), is a subtype of R2.
	     * R1 can be converted to a subtype of R2 by unchecked conversion (§5.1.9).
	     * d1 does not have the same signature as d2 (§8.4.2), and R1 = |R2|.
	     */
	pub fn is_return_type_substituable(&self, other_method_usage: &crate::com::github::javaparser::resolution::method_usage::MethodUsage) -> bool {
		return self.get_declaration().is_return_type_substituable(&other_method_usage.get_declaration().get_return_type())?;
	}
}

impl crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parametrized::ResolvedTypeParametrized for MethodUsage {}