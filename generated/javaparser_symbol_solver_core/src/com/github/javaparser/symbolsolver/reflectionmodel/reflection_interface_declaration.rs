use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations;
use javaparser_core::com::github::javaparser::resolution::logic::conflicting_generic_types_exception::ConflictingGenericTypesException;
use javaparser_core::com::github::javaparser::resolution::logic::inference_context::InferenceContext;
use javaparser_core::com::github::javaparser::resolution::logic::method_resolution_capability::MethodResolutionCapability;
use javaparser_core::com::github::javaparser::resolution::model::lambda_argument_type_placeholder::LambdaArgumentTypePlaceholder;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::null_type::NullType;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::core::resolution::method_usage_resolution_capability::MethodUsageResolutionCapability;
use crate::com::github::javaparser::symbolsolver::core::resolution::symbol_resolution_capability::SymbolResolutionCapability;
use crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration;
use java::lang::reflect::Field;
use java::util;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
pub trait ReflectionInterfaceDeclaration: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration {
	/// ///
	/// /// Fields
	/// ///
	/// ///
	/// /// Constructor
	/// ///
	/// ///
	/// /// Public methods
	/// ///
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool;
	fn get_package_name(&self) -> java::lang::String;
	fn get_class_name(&self) -> java::lang::String;
	fn get_qualified_name(&self) -> java::lang::String;
	fn solve_method(&self, name: &java::lang::String, parameter_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn to_string(&self) -> java::lang::String;
	fn get_usage(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
	fn equals(&self, o: &java::lang::Object) -> bool;
	fn hash_code(&self) -> i32;
	/// Solves method usage with proper generic type inference, including support for varargs methods.
	/// This method first resolves the basic method signature, then performs generic type inference
	/// based on the actual parameter types provided at the call site.
	/// @param name the method name to resolve
	/// @param parameterTypes the actual parameter types at the call site
	/// @param invokationContext the context where the method is invoked
	/// @param typeParameterValues explicit type parameter values (if any)
	/// @return an Optional containing the resolved MethodUsage with inferred types, or empty if resolution fails
	fn solve_method_as_usage(&self, name: &java::lang::String, parameter_types: &java::util::List, invokation_context: &javaparser_core::com::github::javaparser::resolution::context::Context, type_parameter_values: &java::util::List) -> java::util::Optional;
	/// Performs generic type inference on a resolved method usage by analyzing the relationship
	/// between formal parameter types and actual parameter types provided at the call site.
	/// Handles both regular methods and varargs methods with appropriate constraint collection.
	/// @param methodUsage the initially resolved method usage
	/// @param parameterTypes the actual parameter types from the call site
	/// @return an Optional containing the method usage with inferred generic types, or empty if inference fails
	fn perform_type_inference(&self, method_usage: &javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage, parameter_types: &java::util::List) -> java::util::Optional;
	/// Collects type constraints by comparing formal parameter types with actual parameter types.
	/// Automatically detects whether the method is varargs and delegates to the appropriate
	/// constraint collection strategy. Also validates that parameter counts are compatible.
	/// @param methodUsage the method usage to analyze
	/// @param parameterTypes the actual parameter types from the call site
	/// @param inferenceContext the inference context for collecting type constraints
	/// @return a list of type constraints that will be used for generic type resolution
	/// @throws IllegalArgumentException if parameter counts are incompatible
	fn collect_type_constraints(&self, method_usage: &javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage, parameter_types: &java::util::List, inference_context: &javaparser_core::com::github::javaparser::resolution::logic::inference_context::InferenceContext) -> java::util::List;
	/// Validates that the number of actual parameters is compatible with the method signature.
	/// For regular methods, counts must match exactly. For varargs methods, actual parameter
	/// count must be at least the number of required parameters (formal count - 1).
	/// @param isVarArgs whether the method is a varargs method
	/// @param formalParamCount the number of formal parameters in the method signature
	/// @param actualParamCount the number of actual parameters provided at the call site
	/// @throws IllegalArgumentException if parameter counts are incompatible
	fn validate_parameter_count(&self, is_var_args: bool, formal_param_count: i32, actual_param_count: i32) /* thrown(java.lang.IllegalArgumentException) */;
	/// Collects type constraints for regular (non-varargs) methods by creating pairs
	/// between each formal parameter type and its corresponding actual parameter type.
	/// This is a straightforward one-to-one mapping since parameter counts must match exactly.
	/// @param methodUsage the method usage to analyze
	/// @param parameterTypes the actual parameter types from the call site
	/// @param inferenceContext the inference context for collecting constraints
	/// @return a list of type constraints, one for each parameter position
	fn collect_regular_constraints(&self, method_usage: &javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage, parameter_types: &java::util::List, inference_context: &javaparser_core::com::github::javaparser::resolution::logic::inference_context::InferenceContext) -> java::util::List;
	/// Collects type constraints for varargs methods. This involves two phases:
	/// 1. Regular parameters: handled like non-varargs methods (one-to-one mapping)
	/// 2. Varargs parameter: handled specially based on how arguments are passed
	/// The varargs parameter can receive arguments in two ways:
	/// - Direct array passing: method(array) - constraint between array types
	/// - Individual elements: method(elem1, elem2, ...) - constraints between component type and each element
	/// @param methodUsage the varargs method usage to analyze
	/// @param parameterTypes the actual parameter types from the call site
	/// @param inferenceContext the inference context for collecting constraints
	/// @param formalParamCount the total number of formal parameters (including varargs)
	/// @return a list of type constraints covering both regular and varargs parameters
	fn collect_var_args_constraints(&self, method_usage: &javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage, parameter_types: &java::util::List, inference_context: &javaparser_core::com::github::javaparser::resolution::logic::inference_context::InferenceContext, formal_param_count: i32) -> java::util::List;
	/// Processes the varargs parameter by determining how arguments are passed and creating
	/// appropriate type constraints. Handles two scenarios:
	/// 1. Direct array passing: When exactly one argument is passed to varargs and it's an array,
	/// creates a constraint between the formal array type and the actual array type.
	/// Example: method(String[] args) called as method(stringArray)
	/// 2. Individual element passing: When multiple arguments are passed to varargs,
	/// creates constraints between the array's component type and each individual argument.
	/// Example: method(String... args) called as method("a", "b", "c")
	/// @param varargsParamType the formal type of the varargs parameter (must be an array type)
	/// @param parameterTypes all actual parameter types from the call site
	/// @param regularParamCount the number of regular (non-varargs) parameters
	/// @param inferenceContext the inference context for collecting constraints
	/// @param constraints the constraint list to add new constraints to
	/// @throws IllegalStateException if the varargs parameter is not an array type
	fn process_var_args_parameter(&self, varargs_param_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, parameter_types: &java::util::List, regular_param_count: i32, inference_context: &javaparser_core::com::github::javaparser::resolution::logic::inference_context::InferenceContext, constraints: &java::util::List) /* thrown(com.github.javaparser.resolution.logic.ConflictingGenericTypesException | java.lang.IllegalStateException | java.lang.UnsupportedOperationException) */;
	/// Determines whether arguments are being passed directly as an array to the varargs parameter.
	/// This happens when there is exactly one argument for the varargs parameter and that argument
	/// is an array type. This is a special case that requires different constraint handling.
	/// @param parameterTypes all actual parameter types from the call site
	/// @param regularParamCount the number of regular (non-varargs) parameters
	/// @param actualParamCount the total number of actual parameters
	/// @return true if a single array is being passed directly to varargs, false otherwise
	fn is_direct_array_passing(&self, parameter_types: &java::util::List, regular_param_count: i32, actual_param_count: i32) -> bool;
	/// Applies the inferred generic types to the method usage by resolving all collected constraints
	/// and updating both parameter types and return type with their concrete resolved types.
	/// This is the final step that produces a fully resolved MethodUsage with no remaining generic placeholders.
	/// @param methodUsage the method usage to update with resolved types
	/// @param constraints the collected type constraints from parameter analysis
	/// @param inferenceContext the inference context containing all type relationships
	/// @return an Optional containing the fully resolved MethodUsage
	/// @throws ConflictingGenericTypesException if type constraints are contradictory
	fn resolve_inferred_types(&self, method_usage: &mut javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage, constraints: &java::util::List, inference_context: &javaparser_core::com::github::javaparser::resolution::logic::inference_context::InferenceContext) -> java::util::Optional;
	fn can_be_assigned_to(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool;
	fn is_assignable_by(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool;
	fn is_type_parameter(&self) -> bool;
	fn get_field(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration;
	fn get_all_fields(&self) -> java::util::List;
	fn solve_symbol(&self, name: &java::lang::String, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List;
	fn get_declared_methods(&self) -> java::util::Set;
	fn has_field(&self, name: &java::lang::String) -> bool;
	fn get_name(&self) -> java::lang::String;
	fn is_interface(&self) -> bool;
	fn get_interfaces_extended(&self) -> java::util::List;
	fn container_type(&self) -> java::util::Optional;
	fn internal_types(&self) -> java::util::Set;
	fn as_interface(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_interface_declaration::ResolvedInterfaceDeclaration;
	fn has_directly_annotation(&self, canonical_name: &java::lang::String) -> bool;
	fn get_type_parameters(&self) -> java::util::List;
	fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
	fn get_constructors(&self) -> java::util::List;
}

pub struct ReflectionInterfaceDeclaration {
	base: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration,
	clazz: java::lang::Class,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	reflection_class_adapter: crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_class_adapter::ReflectionClassAdapter,
}

impl crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration for ReflectionInterfaceDeclaration {
	/*
	     * Returns all methods which have distinct "enhanced" signature declared in this type and all members.
	     * An "enhanced" signature include the return type which is used sometimes to identify functional interfaces.
	     * This is a different implementation from the previous one which returned all methods which have a distinct
	     * signature (based on method name and qualified parameter types)
	     */
	fn get_all_methods(&self) -> java::util::Set {
		let methods: Set = HashSet::new();
		let methods_signatures: Set = HashSet::new();
		for method_declaration in self.get_declared_methods() {
			let method_usage: MethodUsage = MethodUsage::new(method_declaration);
			methods.add(method_usage);
			let signature: String = method_usage.get_signature()?;
			let return_type: String = method_usage.get_declaration().get_return_type().describe();
			let enhanced_signature: String = String::format("%s %s", return_type, signature);
			methods_signatures.add(enhanced_signature);
		}
		for ancestor in self.get_all_ancestors() {
			let type_parameters_map: List = ancestor.get_type_parameters_map();
			for mu in ancestor.get_declared_methods() {
				// replace type parameters to be able to filter away overridden generified methods
				let mut method_usage: MethodUsage = mu;
				for p in type_parameters_map {
					method_usage = method_usage.replace_type_parameter(p.a, p.b)?;
				}
				let signature: String = method_usage.get_signature()?;
				let return_type: String = method_usage.get_declaration().get_return_type().describe();
				let enhanced_signature: String = String::format("%s %s", return_type, signature);
				if !methods_signatures.contains(enhanced_signature) {
					methods_signatures.add(enhanced_signature);
					methods.add(mu);
				}
			}
		}
		return methods;
	}
	fn is_functional_interface(&self) -> bool { FunctionalInterfaceLogic::get_functional_method(self).isPresent() }
}

impl crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_interface_declaration::ReflectionInterfaceDeclaration for ReflectionInterfaceDeclaration {
	/// ///
	/// /// Fields
	/// ///
	/// ///
	/// /// Constructor
	/// ///
	/// ///
	/// /// Public methods
	/// ///
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool { self.is_assignable_by(ReferenceTypeImpl::new(other)) }
	fn get_package_name(&self) -> java::lang::String {
		if self.clazz.getPackage() != null {
			return self.clazz.getPackage().getName();
		}
		unimplemented!();
	}
	fn get_class_name(&self) -> java::lang::String {
		let canonical_name: String = self.clazz.getCanonicalName();
		if canonical_name != null && self.get_package_name() != null {
			return canonical_name.substring(self.get_package_name().length() + 1);
		}
		unimplemented!();
	}
	fn get_qualified_name(&self) -> java::lang::String { self.clazz.getCanonicalName() }
	fn solve_method(&self, name: &java::lang::String, parameter_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference { ReflectionMethodResolutionLogic::solve_method(name, parameter_types, static_only, self.type_solver, self, self.clazz) }
	fn to_string(&self) -> java::lang::String { self.getClass().getSimpleName() + "{" + "clazz=" + self.clazz.getCanonicalName() + '}' }
	fn get_usage(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType { ReferenceTypeImpl::new(self) }
	fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if !(java::lang::instance_of::<ReflectionInterfaceDeclaration>(o)) {
			return false;
		}
		let that: ReflectionInterfaceDeclaration = o as ReflectionInterfaceDeclaration;
		if !self.clazz.getCanonicalName().equals(&that.clazz.getCanonicalName()) {
			return false;
		}
		return self.get_type_parameters().equals(&that.get_type_parameters());
	}
	fn hash_code(&self) -> i32 { self.clazz.hashCode() }
	/// Solves method usage with proper generic type inference, including support for varargs methods.
	/// This method first resolves the basic method signature, then performs generic type inference
	/// based on the actual parameter types provided at the call site.
	/// @param name the method name to resolve
	/// @param parameterTypes the actual parameter types at the call site
	/// @param invokationContext the context where the method is invoked
	/// @param typeParameterValues explicit type parameter values (if any)
	/// @return an Optional containing the resolved MethodUsage with inferred types, or empty if resolution fails
	fn solve_method_as_usage(&self, name: &java::lang::String, parameter_types: &java::util::List, invokation_context: &javaparser_core::com::github::javaparser::resolution::context::Context, type_parameter_values: &java::util::List) -> java::util::Optional {
		let res: Optional = ReflectionMethodResolutionLogic::solve_method_as_usage(name, parameter_types, self.type_solver, invokation_context, type_parameter_values, self, self.clazz);
		if !res.isPresent() {
			return res;
		}
		return self.perform_type_inference(&res.get(), parameter_types);
	}
	/// Performs generic type inference on a resolved method usage by analyzing the relationship
	/// between formal parameter types and actual parameter types provided at the call site.
	/// Handles both regular methods and varargs methods with appropriate constraint collection.
	/// @param methodUsage the initially resolved method usage
	/// @param parameterTypes the actual parameter types from the call site
	/// @return an Optional containing the method usage with inferred generic types, or empty if inference fails
	fn perform_type_inference(&self, method_usage: &javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage, parameter_types: &java::util::List) -> java::util::Optional {
		let r0 = 'try0: {
			let inference_context: InferenceContext = InferenceContext::new(self.type_solver);
			let constraint_pairs: List = self.collect_type_constraints(method_usage, parameter_types, inference_context);
			return self.resolve_inferred_types(method_usage, constraint_pairs, inference_context);
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<ConflictingGenericTypesException>(e) => {
				return Optional::empty();
			},
			Err(_) => {
				return Optional::empty();
			},
			Ok(_) => {
				return self.resolve_inferred_types(method_usage, constraint_pairs, inference_context);
			}
		}
	}
	/// Collects type constraints by comparing formal parameter types with actual parameter types.
	/// Automatically detects whether the method is varargs and delegates to the appropriate
	/// constraint collection strategy. Also validates that parameter counts are compatible.
	/// @param methodUsage the method usage to analyze
	/// @param parameterTypes the actual parameter types from the call site
	/// @param inferenceContext the inference context for collecting type constraints
	/// @return a list of type constraints that will be used for generic type resolution
	/// @throws IllegalArgumentException if parameter counts are incompatible
	fn collect_type_constraints(&self, method_usage: &javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage, parameter_types: &java::util::List, inference_context: &javaparser_core::com::github::javaparser::resolution::logic::inference_context::InferenceContext) -> java::util::List {
		let is_var_args: bool = method_usage.get_declaration().has_variadic_parameter();
		let formal_param_count: i32 = method_usage.get_no_params();
		let actual_param_count: i32 = parameter_types.size();
		self.validate_parameter_count(is_var_args, formal_param_count, actual_param_count)?;
		if is_var_args {
			return self.collect_var_args_constraints(method_usage, parameter_types, inference_context, formal_param_count);
		} else {
			return self.collect_regular_constraints(method_usage, parameter_types, inference_context);
		}
	}
	/// Validates that the number of actual parameters is compatible with the method signature.
	/// For regular methods, counts must match exactly. For varargs methods, actual parameter
	/// count must be at least the number of required parameters (formal count - 1).
	/// @param isVarArgs whether the method is a varargs method
	/// @param formalParamCount the number of formal parameters in the method signature
	/// @param actualParamCount the number of actual parameters provided at the call site
	/// @throws IllegalArgumentException if parameter counts are incompatible
	fn validate_parameter_count(&self, is_var_args: bool, formal_param_count: i32, actual_param_count: i32) /* thrown(java.lang.IllegalArgumentException) */ {
		if is_var_args && actual_param_count < formal_param_count - 1 {
			return Err(IllegalArgumentException::new("Too few parameters for varargs method"));
		}
		if !is_var_args && actual_param_count != formal_param_count {
			return Err(IllegalArgumentException::new("Parameter count mismatch for non-varargs method"));
		}
	}
	/// Collects type constraints for regular (non-varargs) methods by creating pairs
	/// between each formal parameter type and its corresponding actual parameter type.
	/// This is a straightforward one-to-one mapping since parameter counts must match exactly.
	/// @param methodUsage the method usage to analyze
	/// @param parameterTypes the actual parameter types from the call site
	/// @param inferenceContext the inference context for collecting constraints
	/// @return a list of type constraints, one for each parameter position
	fn collect_regular_constraints(&self, method_usage: &javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage, parameter_types: &java::util::List, inference_context: &javaparser_core::com::github::javaparser::resolution::logic::inference_context::InferenceContext) -> java::util::List {
		let constraints: List = LinkedList::new();
		for i in 0..parameter_types.size() {
			let formal_type: ResolvedType = method_usage.get_param_type(i);
			let actual_type: ResolvedType = parameter_types.get(i);
			constraints.add(&inference_context.add_pair(formal_type, actual_type)?);
		}
		return constraints;
	}
	/// Collects type constraints for varargs methods. This involves two phases:
	/// 1. Regular parameters: handled like non-varargs methods (one-to-one mapping)
	/// 2. Varargs parameter: handled specially based on how arguments are passed
	/// The varargs parameter can receive arguments in two ways:
	/// - Direct array passing: method(array) - constraint between array types
	/// - Individual elements: method(elem1, elem2, ...) - constraints between component type and each element
	/// @param methodUsage the varargs method usage to analyze
	/// @param parameterTypes the actual parameter types from the call site
	/// @param inferenceContext the inference context for collecting constraints
	/// @param formalParamCount the total number of formal parameters (including varargs)
	/// @return a list of type constraints covering both regular and varargs parameters
	fn collect_var_args_constraints(&self, method_usage: &javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage, parameter_types: &java::util::List, inference_context: &javaparser_core::com::github::javaparser::resolution::logic::inference_context::InferenceContext, formal_param_count: i32) -> java::util::List {
		let constraints: List = LinkedList::new();
		let regular_param_count: i32 = formal_param_count - 1;
		// Process regular parameters
		for i in 0..regular_param_count {
			let formal_type: ResolvedType = method_usage.get_param_type(i);
			let actual_type: ResolvedType = parameter_types.get(i);
			constraints.add(&inference_context.add_pair(formal_type, actual_type)?);
		}
		// Process varargs parameter
		if formal_param_count > 0 {
			let varargs_param_type: ResolvedType = method_usage.get_param_type(regular_param_count);
			self.process_var_args_parameter(varargs_param_type, parameter_types, regular_param_count, inference_context, constraints)?;
		}
		return constraints;
	}
	/// Processes the varargs parameter by determining how arguments are passed and creating
	/// appropriate type constraints. Handles two scenarios:
	/// 1. Direct array passing: When exactly one argument is passed to varargs and it's an array,
	/// creates a constraint between the formal array type and the actual array type.
	/// Example: method(String[] args) called as method(stringArray)
	/// 2. Individual element passing: When multiple arguments are passed to varargs,
	/// creates constraints between the array's component type and each individual argument.
	/// Example: method(String... args) called as method("a", "b", "c")
	/// @param varargsParamType the formal type of the varargs parameter (must be an array type)
	/// @param parameterTypes all actual parameter types from the call site
	/// @param regularParamCount the number of regular (non-varargs) parameters
	/// @param inferenceContext the inference context for collecting constraints
	/// @param constraints the constraint list to add new constraints to
	/// @throws IllegalStateException if the varargs parameter is not an array type
	fn process_var_args_parameter(&self, varargs_param_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, parameter_types: &java::util::List, regular_param_count: i32, inference_context: &javaparser_core::com::github::javaparser::resolution::logic::inference_context::InferenceContext, constraints: &java::util::List) /* thrown(com.github.javaparser.resolution.logic.ConflictingGenericTypesException | java.lang.IllegalStateException | java.lang.UnsupportedOperationException) */ {
		if !varargs_param_type.is_array() {
			return Err(IllegalStateException::new("Varargs parameter is not an array type"));
		}
		let component_type: ResolvedType = varargs_param_type.as_array_type()?.get_component_type();
		let actual_param_count: i32 = parameter_types.size();
		if self.is_direct_array_passing(parameter_types, regular_param_count, actual_param_count) {
			// Direct array passing: method(array)
			let actual_array_type: ResolvedType = parameter_types.get(regular_param_count);
			constraints.add(&inference_context.add_pair(varargs_param_type, actual_array_type)?);
		} else {
			// Individual elements passing: method(elem1, elem2, ...)
			for i in regular_param_count..actual_param_count {
				let actual_type: ResolvedType = parameter_types.get(i);
				constraints.add(&inference_context.add_pair(component_type, actual_type)?);
			}
		}
	}
	/// Determines whether arguments are being passed directly as an array to the varargs parameter.
	/// This happens when there is exactly one argument for the varargs parameter and that argument
	/// is an array type. This is a special case that requires different constraint handling.
	/// @param parameterTypes all actual parameter types from the call site
	/// @param regularParamCount the number of regular (non-varargs) parameters
	/// @param actualParamCount the total number of actual parameters
	/// @return true if a single array is being passed directly to varargs, false otherwise
	fn is_direct_array_passing(&self, parameter_types: &java::util::List, regular_param_count: i32, actual_param_count: i32) -> bool { actual_param_count == regular_param_count + 1 && parameter_types.get(regular_param_count).is_array() }
	/// Applies the inferred generic types to the method usage by resolving all collected constraints
	/// and updating both parameter types and return type with their concrete resolved types.
	/// This is the final step that produces a fully resolved MethodUsage with no remaining generic placeholders.
	/// @param methodUsage the method usage to update with resolved types
	/// @param constraints the collected type constraints from parameter analysis
	/// @param inferenceContext the inference context containing all type relationships
	/// @return an Optional containing the fully resolved MethodUsage
	/// @throws ConflictingGenericTypesException if type constraints are contradictory
	fn resolve_inferred_types(&self, method_usage: &mut javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage, constraints: &java::util::List, inference_context: &javaparser_core::com::github::javaparser::resolution::logic::inference_context::InferenceContext) -> java::util::Optional {
		// Resolve return type
		let return_type: ResolvedType = inference_context.add_single(&method_usage.return_type())?;
		// Apply resolved parameter types
		{
			let mut i: i32 = 0;
			while i < constraints.size() && i < method_usage.get_no_params() {
				let resolved_param_type: ResolvedType = inference_context.resolve(&constraints.get(i))?;
				method_usage = method_usage.replace_param_type(i, resolved_param_type)?;
				i += 1;
			}
		}
		// Apply resolved return type
		method_usage = method_usage.replace_return_type(&inference_context.resolve(return_type)?);
		return Optional::of(method_usage);
	}
	fn can_be_assigned_to(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool {
		if java::lang::instance_of::<LambdaArgumentTypePlaceholder>(other) {
			return self.is_functional_interface();
		}
		if other.get_qualified_name().equals(&self.get_qualified_name()) {
			return true;
		}
		if self.clazz.getSuperclass() != null && ReflectionInterfaceDeclaration::new(&self.clazz.getSuperclass(), self.type_solver).can_be_assigned_to(other) {
			return true;
		}
		for interfaze in self.clazz.getInterfaces() {
			if ReflectionInterfaceDeclaration::new(interfaze, self.type_solver).can_be_assigned_to(other) {
				return true;
			}
		}
		// Everything can be assigned to {@code java.lang.Object}
		return other.is_java_lang_object();
	}
	/// ///
	/// /// Fields
	/// ///
	/// ///
	/// /// Constructor
	/// ///
	/// ///
	/// /// Public methods
	/// ///
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool { self.is_assignable_by(ReferenceTypeImpl::new(other)) }
	fn is_type_parameter(&self) -> bool { false }
	fn get_field(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration { self.reflection_class_adapter.get_field(name)? }
	fn get_all_fields(&self) -> java::util::List { self.reflection_class_adapter.get_all_fields() }
	fn solve_symbol(&self, name: &java::lang::String, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		for field in self.clazz.getFields() {
			if field.getName().equals(name) {
				return SymbolReference::solved(ReflectionFieldDeclaration::new(field, type_solver));
			}
		}
		return SymbolReference::unsolved();
	}
	fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List { self.reflection_class_adapter.get_ancestors()? }
	fn get_declared_methods(&self) -> java::util::Set { self.reflection_class_adapter.get_declared_methods() }
	fn has_field(&self, name: &java::lang::String) -> bool { self.reflection_class_adapter.has_field(name) }
	fn get_name(&self) -> java::lang::String { self.clazz.getSimpleName() }
	fn is_interface(&self) -> bool { true }
	fn get_interfaces_extended(&self) -> java::util::List {
		let res: List = ArrayList::new();
		for i in self.clazz.getInterfaces() {
			res.add(ReferenceTypeImpl::new(ReflectionInterfaceDeclaration::new(i, self.type_solver)));
		}
		return res;
	}
	fn container_type(&self) -> java::util::Optional { self.reflection_class_adapter.container_type()? }
	fn internal_types(&self) -> java::util::Set { Arrays::stream(&self.clazz.getDeclaredClasses()).map(|ic| ReflectionFactory::type_declaration_for(ic, self.type_solver)?).collect(&Collectors::toSet()) }
	fn as_interface(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_interface_declaration::ResolvedInterfaceDeclaration { self }
	fn has_directly_annotation(&self, canonical_name: &java::lang::String) -> bool { self.reflection_class_adapter.has_directly_annotation(canonical_name) }
	fn get_type_parameters(&self) -> java::util::List { self.reflection_class_adapter.get_type_parameters() }
	fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier { ReflectionFactory::modifiers_to_access_level(&self.clazz.getModifiers()) }
	fn get_constructors(&self) -> java::util::List { Collections::emptyList() }
}

impl ReflectionInterfaceDeclaration {
	pub fn new(clazz: &java::lang::Class, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) /* thrown(java.lang.IllegalArgumentException) */ -> crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_interface_declaration::ReflectionInterfaceDeclaration {
		let mut self_ = ReflectionInterfaceDeclaration {
			base: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration::new(),
			clazz: null,
			type_solver: null,
			reflection_class_adapter: null,
		};

		if !clazz.isInterface() {
			return Err(IllegalArgumentException::new());
		}
		self_.clazz = clazz;
		self_.typeSolver = type_solver;
		self_.reflectionClassAdapter = ReflectionClassAdapter::new(clazz, type_solver, self_);
		self_
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_interface_declaration::ResolvedInterfaceDeclaration for ReflectionInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration for ReflectionInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for ReflectionInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for ReflectionInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for ReflectionInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for ReflectionInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for ReflectionInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier for ReflectionInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::logic::method_resolution_capability::MethodResolutionCapability for ReflectionInterfaceDeclaration {}

impl crate::com::github::javaparser::symbolsolver::core::resolution::method_usage_resolution_capability::MethodUsageResolutionCapability for ReflectionInterfaceDeclaration {}

impl crate::com::github::javaparser::symbolsolver::core::resolution::symbol_resolution_capability::SymbolResolutionCapability for ReflectionInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration for ReflectionInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for ReflectionInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for ReflectionInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for ReflectionInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for ReflectionInterfaceDeclaration {}