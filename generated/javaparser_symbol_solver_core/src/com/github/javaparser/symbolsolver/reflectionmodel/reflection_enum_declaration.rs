use crate::com::github::javaparser::symbolsolver::reflectionmodel::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::*;
use javaparser_core::com::github::javaparser::resolution::logic::conflicting_generic_types_exception::ConflictingGenericTypesException;
use javaparser_core::com::github::javaparser::resolution::logic::inference_context::InferenceContext;
use javaparser_core::com::github::javaparser::resolution::logic::method_resolution_capability::MethodResolutionCapability;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::core::resolution::method_usage_resolution_capability::MethodUsageResolutionCapability;
use crate::com::github::javaparser::symbolsolver::core::resolution::symbol_resolution_capability::SymbolResolutionCapability;
use crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration;
use java::lang::reflect::Field;
use java::util::*;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
pub trait ReflectionEnumDeclaration: AbstractTypeDeclaration {
	/// ///
	/// /// Fields
	/// ///
	/// ///
	/// /// Constructors
	/// ///
	/// ///
	/// /// Public methods
	/// ///
	fn access_specifier(&self) -> AccessSpecifier;
	fn container_type(&self) -> Optional;
	fn get_package_name(&self) -> String;
	fn get_class_name(&self) -> String;
	fn get_qualified_name(&self) -> String;
	fn get_ancestors(&self, accept_incomplete_list: bool) -> List;
	fn get_field(&self, name: &String) -> ResolvedFieldDeclaration;
	fn has_field(&self, name: &String) -> bool;
	fn get_all_fields(&self) -> List;
	fn get_declared_methods(&self) -> Set;
	fn can_be_assigned_to(&self, other: &ResolvedReferenceTypeDeclaration) -> bool;
	fn is_assignable_by(&self, r#type: &ResolvedType) -> bool;
	fn is_assignable_by(&self, other: &ResolvedReferenceTypeDeclaration) -> bool;
	fn has_directly_annotation(&self, qualified_name: &String) -> bool;
	fn get_name(&self) -> String;
	fn get_type_parameters(&self) -> List;
	fn solve_method(&self, name: &String, parameter_types: &List, static_only: bool) -> SymbolReference;
	fn solve_method_as_usage(&self, name: &String, parameter_types: &List, invokation_context: &Context, type_parameter_values: &List) -> Optional;
	fn solve_symbol(&self, name: &String, type_solver: &TypeSolver) -> SymbolReference;
	fn get_enum_constants(&self) -> List;
	fn internal_types(&self) -> Set;
	fn get_constructors(&self) -> List;
}

pub struct ReflectionEnumDeclaration {
	base: AbstractTypeDeclaration,
	clazz: Class,
	type_solver: TypeSolver,
	reflection_class_adapter: ReflectionClassAdapter,
}

impl AbstractTypeDeclaration for ReflectionEnumDeclaration {
	/*
	     * Returns all methods which have distinct "enhanced" signature declared in this type and all members.
	     * An "enhanced" signature include the return type which is used sometimes to identify functional interfaces.
	     * This is a different implementation from the previous one which returned all methods which have a distinct
	     * signature (based on method name and qualified parameter types)
	     */
	fn get_all_methods(&self) -> Set {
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

impl ReflectionEnumDeclaration for ReflectionEnumDeclaration {
	/// ///
	/// /// Fields
	/// ///
	/// ///
	/// /// Constructors
	/// ///
	/// ///
	/// /// Public methods
	/// ///
	fn access_specifier(&self) -> AccessSpecifier { ReflectionFactory::modifiers_to_access_level(&self.clazz.getModifiers()) }
	fn container_type(&self) -> Optional { self.reflection_class_adapter.container_type()? }
	fn get_package_name(&self) -> String {
		if self.clazz.getPackage() != null {
			return self.clazz.getPackage().getName();
		}
		unimplemented!();
	}
	fn get_class_name(&self) -> String {
		let canonical_name: String = self.clazz.getCanonicalName();
		if canonical_name != null && self.get_package_name() != null {
			return canonical_name.substring(self.get_package_name().length() + 1, &canonical_name.length());
		}
		unimplemented!();
	}
	fn get_qualified_name(&self) -> String { self.clazz.getCanonicalName() }
	fn get_ancestors(&self, accept_incomplete_list: bool) -> List { self.reflection_class_adapter.get_ancestors()? }
	fn get_field(&self, name: &String) -> ResolvedFieldDeclaration { self.reflection_class_adapter.get_field(name)? }
	fn has_field(&self, name: &String) -> bool { self.reflection_class_adapter.has_field(name) }
	fn get_all_fields(&self) -> List { self.reflection_class_adapter.get_all_fields() }
	fn get_declared_methods(&self) -> Set { self.reflection_class_adapter.get_declared_methods() }
	fn can_be_assigned_to(&self, other: &ResolvedReferenceTypeDeclaration) -> bool {
		let other_name: String = other.get_qualified_name();
		// Enums cannot be extended
		if other_name.equals(&self.get_qualified_name()) {
			return true;
		}
		if JAVA_LANG_ENUM.equals(other_name) {
			return true;
		}
		// Enum implements Comparable and Serializable
		if other_name.equals(JAVA_LANG_COMPARABLE) {
			return true;
		}
		if other_name.equals(JAVA_IO_SERIALIZABLE) {
			return true;
		}
		return other.is_java_lang_object();
	}
	fn is_assignable_by(&self, r#type: &ResolvedType) -> bool { self.reflection_class_adapter.is_assignable_by(r#type) }
	fn is_assignable_by(&self, r#type: &ResolvedType) -> bool { self.reflection_class_adapter.is_assignable_by(r#type) }
	fn has_directly_annotation(&self, qualified_name: &String) -> bool { self.reflection_class_adapter.has_directly_annotation(qualified_name) }
	fn get_name(&self) -> String { self.clazz.getSimpleName() }
	fn get_type_parameters(&self) -> List { self.reflection_class_adapter.get_type_parameters() }
	fn solve_method(&self, name: &String, parameter_types: &List, static_only: bool) -> SymbolReference { ReflectionMethodResolutionLogic::solve_method(name, parameter_types, static_only, self.type_solver, self, self.clazz) }
	fn solve_method_as_usage(&self, name: &String, parameter_types: &List, invokation_context: &Context, type_parameter_values: &List) -> Optional {
		let res: Optional = ReflectionMethodResolutionLogic::solve_method_as_usage(name, parameter_types, self.type_solver, invokation_context, type_parameter_values, self, self.clazz);
		if res.isPresent() {
			// We have to replace method type typeParametersValues here
			let inference_context: InferenceContext = InferenceContext::new(self.type_solver);
			let mut method_usage: MethodUsage = res.get();
			let mut i: i32 = 0;
			let parameters: List = LinkedList::new();
			for actual_type in parameter_types {
				let formal_type: ResolvedType = method_usage.get_param_type(i);
				// We need to replace the class type typeParametersValues (while we derive the method ones)
				parameters.add(&inference_context.add_pair(formal_type, actual_type)?);
				i += 1;
			}
			let r0 = 'try0: {
				let return_type: ResolvedType = match inference_context.add_single(&method_usage.return_type()) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
				for j in 0..parameters.size() {
					method_usage = match method_usage.replace_param_type(j, &match inference_context.resolve(&parameters.get(j)) {
						Err(e) => break 'try0 Err(e),
						Ok(s) => s,
					}) {
						Err(e) => break 'try0 Err(e),
						Ok(s) => s,
					};
				}
				method_usage = method_usage.replace_return_type(&match inference_context.resolve(return_type) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				});
				return Optional::of(method_usage);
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
					return Optional::of(method_usage);
				}
			}
		} else {
			return res;
		}
	}
	fn solve_symbol(&self, name: &String, type_solver: &TypeSolver) -> SymbolReference {
		if self.has_enum_constant(name) {
			let enum_constant: ResolvedEnumConstantDeclaration = self.get_enum_constant(name);
			return SymbolReference::solved(enum_constant);
		}
		return SymbolReference::unsolved();
	}
	fn get_enum_constants(&self) -> List { Arrays::stream(&self.clazz.getFields()).filter(Field::isEnumConstant).map(|c| ReflectionEnumConstantDeclaration::new(c, self.type_solver)).collect(&Collectors::toList()) }
	fn internal_types(&self) -> Set { Arrays::stream(&self.clazz.getDeclaredClasses()).map(|ic| ReflectionFactory::type_declaration_for(ic, self.type_solver)?).collect(&Collectors::toSet()) }
	fn get_constructors(&self) -> List { self.reflection_class_adapter.get_constructors() }
}

impl ReflectionEnumDeclaration {
	pub fn new(clazz: &Class, type_solver: &TypeSolver) /* thrown(java.lang.IllegalArgumentException) */ -> ReflectionEnumDeclaration {
		let mut self_ = ReflectionEnumDeclaration {
			base: AbstractTypeDeclaration::new(),
			clazz: null,
			type_solver: null,
			reflection_class_adapter: null,
		};

		if clazz == null {
			return Err(IllegalArgumentException::new("Class should not be null"));
		}
		if clazz.isInterface() {
			return Err(IllegalArgumentException::new("Class should not be an interface"));
		}
		if clazz.isPrimitive() {
			return Err(IllegalArgumentException::new("Class should not represent a primitive class"));
		}
		if clazz.isArray() {
			return Err(IllegalArgumentException::new("Class should not be an array"));
		}
		if clazz.isLocalClass() {
			return Err(IllegalArgumentException::new("Class should not be a local class"));
		}
		if AbstractTypeDeclaration::is_record_type(clazz) {
			return Err(IllegalArgumentException::new("Class should not be a record"));
		}
		if !clazz.isEnum() {
			return Err(IllegalArgumentException::new("Class should be an enum"));
		}
		self_.clazz = clazz;
		self_.typeSolver = type_solver;
		self_.reflectionClassAdapter = ReflectionClassAdapter::new(clazz, type_solver, self_);
		self_
	}
}

impl ResolvedEnumDeclaration for ReflectionEnumDeclaration {}

impl ResolvedReferenceTypeDeclaration for ReflectionEnumDeclaration {}

impl ResolvedTypeDeclaration for ReflectionEnumDeclaration {}

impl ResolvedDeclaration for ReflectionEnumDeclaration {}

impl AssociableToAST for ReflectionEnumDeclaration {}

impl ResolvedTypeParametrizable for ReflectionEnumDeclaration {}

impl HasAccessSpecifier for ReflectionEnumDeclaration {}

impl MethodResolutionCapability for ReflectionEnumDeclaration {}

impl MethodUsageResolutionCapability for ReflectionEnumDeclaration {}

impl SymbolResolutionCapability for ReflectionEnumDeclaration {}

impl ResolvedReferenceTypeDeclaration for ReflectionEnumDeclaration {}

impl ResolvedTypeDeclaration for ReflectionEnumDeclaration {}

impl ResolvedDeclaration for ReflectionEnumDeclaration {}

impl AssociableToAST for ReflectionEnumDeclaration {}

impl ResolvedTypeParametrizable for ReflectionEnumDeclaration {}