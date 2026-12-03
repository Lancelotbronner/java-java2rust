use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations;
use javaparser_core::com::github::javaparser::resolution::logic::method_resolution_capability::MethodResolutionCapability;
use javaparser_core::com::github::javaparser::resolution::logic::method_resolution_logic::MethodResolutionLogic;
use javaparser_core::com::github::javaparser::resolution::model::lambda_argument_type_placeholder::LambdaArgumentTypePlaceholder;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::core::resolution::method_usage_resolution_capability::MethodUsageResolutionCapability;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::context_helper::ContextHelper;
use crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration;
use crate::com::github::javaparser::symbolsolver::reflectionmodel::comparators::method_comparator::MethodComparator;
use java::lang::reflect::Field;
use java::lang::reflect::Method;
use java::lang::reflect::Modifier;
use java::util;
use java::util::function::Predicate;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
pub trait ReflectionRecordDeclaration: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration {
	/// ///
	/// /// Fields
	/// ///
	/// ///
	/// /// Constructors
	/// ///
	/// ///
	/// /// Public methods
	/// ///
	fn get_declared_methods(&self) -> java::util::Set;
	fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List;
	fn equals(&self, o: &java::lang::Object) -> bool;
	fn hash_code(&self) -> i32;
	fn get_package_name(&self) -> java::lang::String;
	fn get_class_name(&self) -> java::lang::String;
	fn get_qualified_name(&self) -> java::lang::String;
	fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn to_string(&self) -> java::lang::String;
	fn get_usage(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
	fn solve_method_as_usage(&self, name: &java::lang::String, arguments_types: &java::util::List, invokation_context: &javaparser_core::com::github::javaparser::resolution::context::Context, type_parameter_values: &java::util::List) -> java::util::Optional;
	fn can_be_assigned_to(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool;
	fn is_assignable_by(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool;
	fn is_type_parameter(&self) -> bool;
	fn get_field(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration;
	fn get_all_fields(&self) -> java::util::List;
	fn solve_symbol(&self, name: &java::lang::String, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn has_directly_annotation(&self, canonical_name: &java::lang::String) -> bool;
	fn has_field(&self, name: &java::lang::String) -> bool;
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool;
	fn get_name(&self) -> java::lang::String;
	fn is_field(&self) -> bool;
	fn is_parameter(&self) -> bool;
	fn is_type(&self) -> bool;
	fn is_record(&self) -> bool;
	fn get_super_class(&self) -> java::util::Optional;
	fn get_all_super_classes(&self) -> java::util::List;
	fn get_interfaces(&self) -> java::util::List;
	fn get_all_interfaces(&self) -> java::util::List;
	fn is_interface(&self) -> bool;
	fn get_type_parameters(&self) -> java::util::List;
	fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
	fn get_constructors(&self) -> java::util::List;
	fn container_type(&self) -> java::util::Optional;
	fn internal_types(&self) -> java::util::Set;
	fn to_ast(&self) -> java::util::Optional;
	/// ///
	/// /// Protected methods
	/// ///
	fn record(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
	fn object(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
}

pub struct ReflectionRecordDeclaration {
	base: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration,
	clazz: java::lang::Class,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	reflection_class_adapter: crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_class_adapter::ReflectionClassAdapter,
}

impl crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration for ReflectionRecordDeclaration {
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

impl crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_record_declaration::ReflectionRecordDeclaration for ReflectionRecordDeclaration {
	/// ///
	/// /// Fields
	/// ///
	/// ///
	/// /// Constructors
	/// ///
	/// ///
	/// /// Public methods
	/// ///
	fn get_declared_methods(&self) -> java::util::Set { self.reflection_class_adapter.get_declared_methods() }
	fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List { self.reflection_class_adapter.get_ancestors()? }
	fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: ReflectionRecordDeclaration = o as ReflectionRecordDeclaration;
		if !self.clazz.getCanonicalName().equals(&that.clazz.getCanonicalName()) {
			return false;
		}
		return true;
	}
	fn hash_code(&self) -> i32 { self.clazz.hashCode() }
	fn get_package_name(&self) -> java::lang::String {
		if self.clazz.getPackage() != null {
			return self.clazz.getPackage().getName();
		}
		unimplemented!();
	}
	fn get_class_name(&self) -> java::lang::String {
		let canonical_name: String = self.clazz.getCanonicalName();
		if canonical_name != null && self.get_package_name() != null {
			return canonical_name.substring(self.get_package_name().length() + 1, &canonical_name.length());
		}
		unimplemented!();
	}
	fn get_qualified_name(&self) -> java::lang::String { self.clazz.getCanonicalName() }
	fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let static_filter: Predicate = |m| !static_only || (static_only && Modifier::isStatic(&m.getModifiers()));
		let candidate_solved_methods: List = ArrayList::new();
		// First consider the directly-declared methods.
		let methods: List = Arrays::stream(&self.clazz.getDeclaredMethods()).filter(|m| m.getName().equals(name)).filter(static_filter).filter(|method| !method.isBridge()).filter(|method| !method.isSynthetic()).sorted(MethodComparator::new()).collect(&Collectors::toList());
		// Transform into resolved method declarations
		for method in methods {
			let method_declaration: ResolvedMethodDeclaration = ReflectionMethodDeclaration::new(method, self.type_solver);
			candidate_solved_methods.add(method_declaration);
			// no need to search for overloaded/inherited candidateSolvedMethods if the method has no parameters
			if arguments_types.isEmpty() && method_declaration.get_number_of_params() == 0 {
				return SymbolReference::solved(method_declaration);
			}
		}
		// Next consider methods declared within extended superclasses.
		self.get_super_class().flatMap(ResolvedReferenceType::getTypeDeclaration).ifPresent(|super_class_type_declaration| {
			let r#ref: SymbolReference<ResolvedMethodDeclaration> = MethodResolutionLogic::solve_method_in_type(super_class_type_declaration, name, arguments_types, static_only)?;
			if r#ref.is_solved() {
				candidate_solved_methods.add(&r#ref.get_corresponding_declaration());
			}
		});
		// Next consider methods declared within implemented interfaces.
		for interface_declaration in self.get_interfaces() {
			interface_declaration.get_type_declaration().ifPresent(|interface_type_declaration| {
				let r#ref: SymbolReference<ResolvedMethodDeclaration> = MethodResolutionLogic::solve_method_in_type(interface_type_declaration, name, arguments_types, static_only)?;
				if r#ref.is_solved() {
					candidate_solved_methods.add(&r#ref.get_corresponding_declaration());
				}
			});
		}
		// when candidateSolvedMethods is empty.
		if candidate_solved_methods.isEmpty() {
			return SymbolReference::unsolved(java::lang::class_of::<ResolvedMethodDeclaration>());
		}
		return MethodResolutionLogic::find_most_applicable(candidate_solved_methods, name, arguments_types, self.type_solver)?;
	}
	fn to_string(&self) -> java::lang::String { self.getClass().getSimpleName() + "{" + "clazz=" + self.get_id() + '}' }
	fn get_usage(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType { ReferenceTypeImpl::new(self) }
	fn solve_method_as_usage(&self, name: &java::lang::String, arguments_types: &java::util::List, invokation_context: &javaparser_core::com::github::javaparser::resolution::context::Context, type_parameter_values: &java::util::List) -> java::util::Optional {
		let method_usages: List = ArrayList::new();
		let all_methods: List = Arrays::stream(&self.clazz.getDeclaredMethods()).filter(|m| m.getName().equals(name)).sorted(MethodComparator::new()).collect(&Collectors::toList());
		for method in all_methods {
			if method.isBridge() || method.isSynthetic() {
				continue;
			}
			let method_declaration: ResolvedMethodDeclaration = ReflectionMethodDeclaration::new(method, self.type_solver);
			let mut method_usage: MethodUsage = MethodUsage::new(method_declaration);
			{
				let mut i: i32 = 0;
				while i < self.get_type_parameters().size() && i < type_parameter_values.size() {
					let tp_to_replace: ResolvedTypeParameterDeclaration = self.get_type_parameters().get(i);
					let new_value: ResolvedType = type_parameter_values.get(i);
					method_usage = method_usage.replace_type_parameter(tp_to_replace, new_value)?;
					i += 1;
				}
			}
			method_usages.add(method_usage);
			// no need to search for overloaded/inherited methodUsages if the method has no parameters
			if arguments_types.isEmpty() && method_usage.get_no_params() == 0 {
				return Optional::of(method_usage);
			}
		}
		self.get_super_class().ifPresent(|super_class| {
			super_class.get_type_declaration().ifPresent(|super_class_type_declaration| {
				ContextHelper::solve_method_as_usage(super_class_type_declaration, name, arguments_types, invokation_context, type_parameter_values)?.ifPresent(methodUsages::add);
			});
		});
		for interface_declaration in self.get_interfaces() {
			interface_declaration.get_type_declaration().flatMap(|super_class_type_declaration| interface_declaration.get_type_declaration()).flatMap(|interface_type_declaration| ContextHelper::solve_method_as_usage(interface_type_declaration, name, arguments_types, invokation_context, type_parameter_values)?).ifPresent(methodUsages::add);
		}
		let r#ref: Optional = MethodResolutionLogic::find_most_applicable_usage(method_usages, name, arguments_types, self.type_solver)?;
		return r#ref;
	}
	fn can_be_assigned_to(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool {
		if java::lang::instance_of::<LambdaArgumentTypePlaceholder>(other) {
			return self.is_functional_interface();
		}
		if other.get_qualified_name().equals(&self.get_qualified_name()) {
			return true;
		}
		if self.clazz.getSuperclass() != null && ReflectionRecordDeclaration::new(&self.clazz.getSuperclass(), self.type_solver).can_be_assigned_to(other) {
			return true;
		}
		for interfaze in self.clazz.getInterfaces() {
			if ReflectionInterfaceDeclaration::new(interfaze, self.type_solver).can_be_assigned_to(other) {
				return true;
			}
		}
		return false;
	}
	fn is_assignable_by(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool { self.reflection_class_adapter.is_assignable_by(r#type) }
	fn is_type_parameter(&self) -> bool { false }
	fn get_field(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration { self.reflection_class_adapter.get_field(name)? }
	fn get_all_fields(&self) -> java::util::List { self.reflection_class_adapter.get_all_fields() }
	fn solve_symbol(&self, name: &java::lang::String, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		for field in self.clazz.getFields() {
			if field.getName().equals(name) {
				return SymbolReference::solved(ReflectionFieldDeclaration::new(field, type_solver));
			}
		}
		return SymbolReference::unsolved(java::lang::class_of::<ResolvedValueDeclaration>());
	}
	fn has_directly_annotation(&self, canonical_name: &java::lang::String) -> bool { self.reflection_class_adapter.has_directly_annotation(canonical_name) }
	fn has_field(&self, name: &java::lang::String) -> bool { self.reflection_class_adapter.has_field(name) }
	fn is_assignable_by(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool { self.reflection_class_adapter.is_assignable_by(r#type) }
	fn get_name(&self) -> java::lang::String { self.clazz.getSimpleName() }
	fn is_field(&self) -> bool { false }
	fn is_parameter(&self) -> bool { false }
	fn is_type(&self) -> bool { true }
	fn is_record(&self) -> bool { true }
	fn get_super_class(&self) -> java::util::Optional {
		if !self.reflection_class_adapter.get_super_class()?.isPresent() {
			return Optional::empty();
		}
		return Optional::of(&self.reflection_class_adapter.get_super_class()?.get());
	}
	fn get_all_super_classes(&self) -> java::util::List {
		let superclasses: List = ArrayList::new();
		self.get_super_class()?.ifPresent(|super_class| {
			superclasses.add(super_class);
			superclasses.addAll(&super_class.get_all_classes_ancestors());
		});
		if superclasses.removeIf(ResolvedReferenceType::isJavaLangObject) {
			superclasses.add(&self.object());
		}
		return superclasses;
	}
	fn get_interfaces(&self) -> java::util::List { self.reflection_class_adapter.get_interfaces()? }
	fn get_all_interfaces(&self) -> java::util::List {
		let interfaces: List = ArrayList::new();
		for interface_declaration in self.get_interfaces()? {
			interfaces.add(interface_declaration);
			interfaces.addAll(&interface_declaration.get_all_interfaces_ancestors());
		}
		self.get_super_class()?.ifPresent(|super_class| {
			interfaces.addAll(&super_class.get_all_interfaces_ancestors());
		});
		return interfaces;
	}
	fn is_interface(&self) -> bool { self.clazz.isInterface() }
	fn get_type_parameters(&self) -> java::util::List { self.reflection_class_adapter.get_type_parameters() }
	fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier { ReflectionFactory::modifiers_to_access_level(&self.clazz.getModifiers()) }
	fn get_constructors(&self) -> java::util::List { self.reflection_class_adapter.get_constructors() }
	fn container_type(&self) -> java::util::Optional { self.reflection_class_adapter.container_type()? }
	fn internal_types(&self) -> java::util::Set { Arrays::stream(&self.clazz.getDeclaredClasses()).map(|ic| ReflectionFactory::type_declaration_for(ic, self.type_solver)?).collect(&Collectors::toSet()) }
	fn to_ast(&self) -> java::util::Optional { Optional::empty() }
	/// ///
	/// /// Protected methods
	/// ///
	fn record(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType { ReferenceTypeImpl::new(&self.type_solver.get_solved_java_lang_record()?) }
	fn object(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType { ReferenceTypeImpl::new(&self.type_solver.get_solved_java_lang_object()?) }
}

impl ReflectionRecordDeclaration {
	pub fn new(clazz: &java::lang::Class, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) /* thrown(java.lang.IllegalArgumentException) */ -> crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_record_declaration::ReflectionRecordDeclaration {
		let mut self_ = ReflectionRecordDeclaration {
			base: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration::new(),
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
		if clazz.isEnum() {
			return Err(IllegalArgumentException::new("Class should not be an enum"));
		}
		if !crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration::is_record_type(clazz) {
			return Err(IllegalArgumentException::new("Class should be a record"));
		}
		self_.clazz = clazz;
		self_.typeSolver = type_solver;
		self_.reflectionClassAdapter = ReflectionClassAdapter::new(clazz, type_solver, self_);
		self_
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_record_declaration::ResolvedRecordDeclaration for ReflectionRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration for ReflectionRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for ReflectionRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for ReflectionRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for ReflectionRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for ReflectionRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for ReflectionRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier for ReflectionRecordDeclaration {}

impl crate::com::github::javaparser::resolution::logic::method_resolution_capability::MethodResolutionCapability for ReflectionRecordDeclaration {}

impl crate::com::github::javaparser::symbolsolver::core::resolution::method_usage_resolution_capability::MethodUsageResolutionCapability for ReflectionRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration for ReflectionRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for ReflectionRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for ReflectionRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for ReflectionRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for ReflectionRecordDeclaration {}