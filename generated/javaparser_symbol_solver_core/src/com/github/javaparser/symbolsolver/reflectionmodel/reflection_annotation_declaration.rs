use crate::com::github::javaparser::symbolsolver::reflectionmodel::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::*;
use javaparser_core::com::github::javaparser::resolution::logic::conflicting_generic_types_exception::ConflictingGenericTypesException;
use javaparser_core::com::github::javaparser::resolution::logic::inference_context::InferenceContext;
use javaparser_core::com::github::javaparser::resolution::logic::method_resolution_capability::MethodResolutionCapability;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::core::resolution::method_usage_resolution_capability::MethodUsageResolutionCapability;
use crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration;
use java::lang::annotation::Inherited;
use java::util::*;
use java::util::stream::Collectors;
use java::util::stream::Stream;

/// @author Malte Skoruppa
pub trait ReflectionAnnotationDeclaration: AbstractTypeDeclaration {
	/// ///
	/// /// Fields
	/// ///
	/// ///
	/// /// Constructor
	/// ///
	/// ///
	/// /// Public methods
	/// ///
	fn get_package_name(&self) -> String;
	fn get_class_name(&self) -> String;
	fn get_qualified_name(&self) -> String;
	fn to_string(&self) -> String;
	fn equals(&self, o: &Object) -> bool;
	fn hash_code(&self) -> i32;
	fn is_assignable_by(&self, r#type: &ResolvedType) -> bool;
	fn is_assignable_by(&self, other: &ResolvedReferenceTypeDeclaration) -> bool;
	fn has_directly_annotation(&self, canonical_name: &String) -> bool;
	fn get_all_fields(&self) -> List;
	fn get_ancestors(&self, accept_incomplete_list: bool) -> List;
	fn get_declared_methods(&self) -> Set;
	fn get_name(&self) -> String;
	fn container_type(&self) -> Optional;
	/// Annotation declarations cannot have type parameters and hence this method always returns an empty list.
	/// @return An empty list.
	fn get_type_parameters(&self) -> List;
	fn internal_types(&self) -> Set;
	fn get_constructors(&self) -> List;
	fn get_annotation_members(&self) -> List;
	fn solve_method_as_usage(&self, name: &String, parameter_types: &List, invokation_context: &Context, type_parameter_values: &List) -> Optional;
	fn solve_method(&self, name: &String, arguments_types: &List, static_only: bool) -> SymbolReference;
	fn is_inheritable(&self) -> bool;
}

pub struct ReflectionAnnotationDeclaration {
	base: AbstractTypeDeclaration,
	clazz: Class,
	type_solver: TypeSolver,
	reflection_class_adapter: ReflectionClassAdapter,
}

impl AbstractTypeDeclaration for ReflectionAnnotationDeclaration {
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

impl ReflectionAnnotationDeclaration for ReflectionAnnotationDeclaration {
	/// ///
	/// /// Fields
	/// ///
	/// ///
	/// /// Constructor
	/// ///
	/// ///
	/// /// Public methods
	/// ///
	fn get_package_name(&self) -> String {
		if self.clazz.getPackage() != null {
			return self.clazz.getPackage().getName();
		}
		return "";
	}
	fn get_class_name(&self) -> String {
		let qualified_name: String = self.get_qualified_name();
		if qualified_name.contains(".") {
			return qualified_name.substring(qualified_name.lastIndexOf(".") + 1);
		}
		return qualified_name;
	}
	fn get_qualified_name(&self) -> String { self.clazz.getCanonicalName() }
	fn to_string(&self) -> String { self.getClass().getSimpleName() + "{" + "clazz=" + self.clazz.getCanonicalName() + '}' }
	fn equals(&self, o: &Object) -> bool {
		if self == o {
			return true;
		}
		if !(java::lang::instance_of::<ReflectionAnnotationDeclaration>(o)) {
			return false;
		}
		let that: ReflectionAnnotationDeclaration = o as ReflectionAnnotationDeclaration;
		return self.clazz.getCanonicalName().equals(&that.clazz.getCanonicalName());
	}
	fn hash_code(&self) -> i32 { self.clazz.getCanonicalName().hashCode() }
	fn is_assignable_by(&self, r#type: &ResolvedType) -> bool {
		// TODO #1836
		return Err(UnsupportedOperationException::new());
	}
	fn is_assignable_by(&self, r#type: &ResolvedType) -> bool {
		// TODO #1836
		return Err(UnsupportedOperationException::new());
	}
	fn has_directly_annotation(&self, canonical_name: &String) -> bool { self.reflection_class_adapter.has_directly_annotation(canonical_name) }
	fn get_all_fields(&self) -> List { self.reflection_class_adapter.get_all_fields() }
	fn get_ancestors(&self, accept_incomplete_list: bool) -> List { self.reflection_class_adapter.get_ancestors() }
	fn get_declared_methods(&self) -> Set {
		// TODO #1838
		return Err(UnsupportedOperationException::new());
	}
	fn get_name(&self) -> String { self.clazz.getSimpleName() }
	fn container_type(&self) -> Optional {
		// TODO #1841
		return Err(UnsupportedOperationException::new("containerType() is not supported for " + self.getClass().getCanonicalName()));
	}
	/// Annotation declarations cannot have type parameters and hence this method always returns an empty list.
	/// @return An empty list.
	fn get_type_parameters(&self) -> List { Collections::emptyList() }
	fn internal_types(&self) -> Set { Arrays::stream(&self.clazz.getDeclaredClasses()).map(|ic| ReflectionFactory::type_declaration_for(ic, self.type_solver)?).collect(&Collectors::toSet()) }
	fn get_constructors(&self) -> List { Collections::emptyList() }
	fn get_annotation_members(&self) -> List { Stream::of(&self.clazz.getDeclaredMethods()).map(|m| ReflectionAnnotationMemberDeclaration::new(m, self.type_solver)).collect(&Collectors::toList()) }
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
	fn solve_method(&self, name: &String, arguments_types: &List, static_only: bool) -> SymbolReference { ReflectionMethodResolutionLogic::solve_method(name, arguments_types, static_only, self.type_solver, self, self.clazz) }
	fn is_inheritable(&self) -> bool { self.clazz.getAnnotation(java::lang::class_of::<Inherited>()) != null }
}

impl ReflectionAnnotationDeclaration {
	pub fn new(clazz: &Class, type_solver: &TypeSolver) /* thrown(java.lang.IllegalArgumentException) */ -> ReflectionAnnotationDeclaration {
		let mut self_ = ReflectionAnnotationDeclaration {
			base: AbstractTypeDeclaration::new(),
			clazz: null,
			type_solver: null,
			reflection_class_adapter: null,
		};

		if !clazz.isAnnotation() {
			return Err(IllegalArgumentException::new("The given type is not an annotation."));
		}
		self_.clazz = clazz;
		self_.typeSolver = type_solver;
		self_.reflectionClassAdapter = ReflectionClassAdapter::new(clazz, type_solver, self_);
		self_
	}
}

impl ResolvedAnnotationDeclaration for ReflectionAnnotationDeclaration {}

impl ResolvedReferenceTypeDeclaration for ReflectionAnnotationDeclaration {}

impl ResolvedTypeDeclaration for ReflectionAnnotationDeclaration {}

impl ResolvedDeclaration for ReflectionAnnotationDeclaration {}

impl AssociableToAST for ReflectionAnnotationDeclaration {}

impl ResolvedTypeParametrizable for ReflectionAnnotationDeclaration {}

impl MethodUsageResolutionCapability for ReflectionAnnotationDeclaration {}

impl MethodResolutionCapability for ReflectionAnnotationDeclaration {}

impl ResolvedReferenceTypeDeclaration for ReflectionAnnotationDeclaration {}

impl ResolvedTypeDeclaration for ReflectionAnnotationDeclaration {}

impl ResolvedDeclaration for ReflectionAnnotationDeclaration {}

impl AssociableToAST for ReflectionAnnotationDeclaration {}

impl ResolvedTypeParametrizable for ReflectionAnnotationDeclaration {}