use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use javaparser_core::com::github::javaparser::resolution::declarations;
use javaparser_core::com::github::javaparser::resolution::logic::method_resolution_capability::MethodResolutionCapability;
use javaparser_core::com::github::javaparser::resolution::model::lambda_argument_type_placeholder::LambdaArgumentTypePlaceholder;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::core::resolution::method_usage_resolution_capability::MethodUsageResolutionCapability;
use crate::com::github::javaparser::symbolsolver::core::resolution::symbol_resolution_capability::SymbolResolutionCapability;
use crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration;
use crate::com::github::javaparser::symbolsolver::resolution::symbol_solver::SymbolSolver;
use java::util::ArrayList;
use java::util::List;
use java::util::Optional;
use java::util::Set;
// use javassist::CtClass;  // no such package in this run
// use javassist::CtField;  // no such package in this run

/// @author Federico Tomassetti
pub trait JavassistRecordDeclaration: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration {
	fn has_directly_annotation(&self, canonical_name: &java::lang::String) -> bool;
	/*
	     * Returns a set of the declared annotation on this type
	     */
	fn get_declared_annotations(&self) -> java::util::Set;
	fn get_declared_methods(&self) -> java::util::Set;
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool;
	fn equals(&self, o: &java::lang::Object) -> bool;
	fn hash_code(&self) -> i32;
	fn get_package_name(&self) -> java::lang::String;
	fn get_class_name(&self) -> java::lang::String;
	fn get_qualified_name(&self) -> java::lang::String;
	fn solve_method_as_usage(&self, name: &java::lang::String, arguments_types: &java::util::List, invokation_context: &javaparser_core::com::github::javaparser::resolution::context::Context, type_parameter_values: &java::util::List) -> java::util::Optional;
	fn solve_symbol(&self, name: &java::lang::String, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn solve_symbol_for_f_q_n(&self, symbol_name: &java::lang::String, fqn: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn get_interface_f_q_ns(&self) -> &[java::lang::String];
	fn get_superclass_f_q_n(&self) -> java::lang::String;
	fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List;
	fn get_usage(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
	fn can_be_assigned_to(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool;
	fn is_assignable_by(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool;
	fn is_type_parameter(&self) -> bool;
	fn get_all_fields(&self) -> java::util::List;
	fn get_name(&self) -> java::lang::String;
	fn is_field(&self) -> bool;
	fn is_parameter(&self) -> bool;
	fn is_type(&self) -> bool;
	fn get_super_class(&self) -> java::util::Optional;
	fn get_interfaces(&self) -> java::util::List;
	fn get_all_super_classes(&self) -> java::util::List;
	fn get_all_interfaces(&self) -> java::util::List;
	fn is_interface(&self) -> bool;
	fn to_string(&self) -> java::lang::String;
	fn get_type_parameters(&self) -> java::util::List;
	fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
	fn get_constructors(&self) -> java::util::List;
	fn container_type(&self) -> java::util::Optional;
	fn internal_types(&self) -> java::util::Set;
	fn get_internal_type(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
	fn has_internal_type(&self, name: &java::lang::String) -> bool;
	fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
}

pub struct JavassistRecordDeclaration {
	base: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration,
	ct_class: /* Java */ CtClass,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	javassist_type_declaration_adapter: crate::com::github::javaparser::symbolsolver::javassistmodel::javassist_type_declaration_adapter::JavassistTypeDeclarationAdapter,
}

impl crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration for JavassistRecordDeclaration {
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

impl crate::com::github::javaparser::symbolsolver::javassistmodel::javassist_record_declaration::JavassistRecordDeclaration for JavassistRecordDeclaration {
	fn has_directly_annotation(&self, canonical_name: &java::lang::String) -> bool { self.ct_class.has_annotation(canonical_name) }
	/*
	     * Returns a set of the declared annotation on this type
	     */
	fn get_declared_annotations(&self) -> java::util::Set { self.javassist_type_declaration_adapter.get_declared_annotations() }
	fn get_declared_methods(&self) -> java::util::Set { self.javassist_type_declaration_adapter.get_declared_methods() }
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool { self.javassist_type_declaration_adapter.is_assignable_by(other) }
	fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: JavassistRecordDeclaration = o as JavassistRecordDeclaration;
		return self.ct_class.equals(that.ctClass);
	}
	fn hash_code(&self) -> i32 { self.ct_class.hash_code() }
	fn get_package_name(&self) -> java::lang::String { self.ct_class.get_package_name() }
	fn get_class_name(&self) -> java::lang::String {
		let class_name: String = self.ct_class.get_name().replace('$', '.');
		if self.get_package_name() != null {
			return class_name.substring(self.get_package_name().length() + 1);
		}
		return class_name;
	}
	fn get_qualified_name(&self) -> java::lang::String { self.ct_class.get_name().replace('$', '.') }
	fn solve_method_as_usage(&self, name: &java::lang::String, arguments_types: &java::util::List, invokation_context: &javaparser_core::com::github::javaparser::resolution::context::Context, type_parameter_values: &java::util::List) -> java::util::Optional { JavassistUtils::solve_method_as_usage(name, arguments_types, self.type_solver, invokation_context, type_parameter_values, self, self.ct_class) }
	fn solve_symbol(&self, name: &java::lang::String, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		for field in self.ct_class.get_declared_fields() {
			if field.get_name().equals(name) {
				return SymbolReference::solved(JavassistFieldDeclaration::new(field, type_solver));
			}
		}
		/* final */ let superclass_f_q_n: String = self.get_superclass_f_q_n();
		let r#ref: SymbolReference<? extends ResolvedValueDeclaration> = self.solve_symbol_for_f_q_n(name, superclass_f_q_n);
		if r#ref.is_solved() {
			return r#ref;
		}
		let interface_f_q_ns: [String; _] = self.get_interface_f_q_ns();
		for interface_f_q_n in interface_f_q_ns {
			let interface_ref: SymbolReference<? extends ResolvedValueDeclaration> = self.solve_symbol_for_f_q_n(name, interface_f_q_n);
			if interface_ref.is_solved() {
				return interface_ref;
			}
		}
		return SymbolReference::unsolved();
	}
	fn solve_symbol_for_f_q_n(&self, symbol_name: &java::lang::String, fqn: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		if fqn == null {
			return SymbolReference::unsolved();
		}
		let fqn_type_declaration: ResolvedReferenceTypeDeclaration = self.type_solver.solve_type(fqn)?;
		return SymbolSolver::new(self.type_solver).solve_symbol_in_type(fqn_type_declaration, symbol_name);
	}
	fn get_interface_f_q_ns(&self) -> &[java::lang::String] { self.ct_class.get_class_file().get_interfaces() }
	fn get_superclass_f_q_n(&self) -> java::lang::String { self.ct_class.get_class_file().get_superclass() }
	fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List { self.javassist_type_declaration_adapter.get_ancestors(accept_incomplete_list)? }
	fn get_usage(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType { ReferenceTypeImpl::new(self) }
	fn can_be_assigned_to(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool {
		if java::lang::instance_of::<LambdaArgumentTypePlaceholder>(other) {
			return self.is_functional_interface();
		}
		if other.get_qualified_name().equals(&self.get_qualified_name()) {
			return true;
		}
		let o_super_class: Optional = self.javassist_type_declaration_adapter.get_super_class()?;
		if o_super_class.isPresent() {
			let super_class: ResolvedReferenceType = o_super_class.get();
			let o_decl: Optional = super_class.get_type_declaration();
			if o_decl.isPresent() && o_decl.get().can_be_assigned_to(other) {
				return true;
			}
		}
		for interfaze in self.javassist_type_declaration_adapter.get_interfaces() {
			if interfaze.get_type_declaration().isPresent() && interfaze.get_type_declaration().get().can_be_assigned_to(other) {
				return true;
			}
		}
		return false;
	}
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool { self.javassist_type_declaration_adapter.is_assignable_by(other) }
	fn is_type_parameter(&self) -> bool { false }
	fn get_all_fields(&self) -> java::util::List { self.javassist_type_declaration_adapter.get_declared_fields() }
	fn get_name(&self) -> java::lang::String {
		let name_elements: [String; _] = self.ct_class.get_simple_name().replace('$', '.').split("\\.");
		return name_elements[name_elements.length - 1];
	}
	fn is_field(&self) -> bool { false }
	fn is_parameter(&self) -> bool { false }
	fn is_type(&self) -> bool { true }
	fn get_super_class(&self) -> java::util::Optional { self.javassist_type_declaration_adapter.get_super_class()? }
	fn get_interfaces(&self) -> java::util::List { self.javassist_type_declaration_adapter.get_interfaces() }
	fn get_all_super_classes(&self) -> java::util::List {
		let superclasses: List = ArrayList::new();
		self.get_super_class()?.ifPresent(|super_class| {
			superclasses.add(super_class);
			superclasses.addAll(&super_class.get_all_classes_ancestors());
		});
		return superclasses;
	}
	fn get_all_interfaces(&self) -> java::util::List {
		let interfaces: List = ArrayList::new();
		for interface_declaration in self.get_interfaces() {
			interfaces.add(interface_declaration);
			interfaces.addAll(&interface_declaration.get_all_interfaces_ancestors());
		}
		self.get_super_class()?.ifPresent(|super_class| {
			interfaces.addAll(&super_class.get_all_interfaces_ancestors());
		});
		return interfaces;
	}
	fn is_interface(&self) -> bool { self.ct_class.is_interface() }
	fn to_string(&self) -> java::lang::String { "JavassistClassDeclaration {" + self.ct_class.get_name() + '}' }
	fn get_type_parameters(&self) -> java::util::List { self.javassist_type_declaration_adapter.get_type_parameters()? }
	fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier { JavassistFactory::modifiers_to_access_level(&self.ct_class.get_modifiers()) }
	fn get_constructors(&self) -> java::util::List { self.javassist_type_declaration_adapter.get_constructors() }
	fn container_type(&self) -> java::util::Optional { self.javassist_type_declaration_adapter.container_type()? }
	fn internal_types(&self) -> java::util::Set { self.javassist_type_declaration_adapter.internal_types()? }
	fn get_internal_type(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		/* 
	        The name of the ReferenceTypeDeclaration could be composed of the internal class and the outer class, e.g. A$B. That's why we search the internal type in the ending part.
	        In case the name is composed of the internal type only, i.e. f.getName() returns B, it will also works.
	         */ 
		let r#type: Optional = self.internal_types()?.stream().filter(|f| f.get_name().endsWith(name)).findFirst();
		return r#type.orElseThrow(|| UnsolvedSymbolException::new("Internal type not found: " + name));
	}
	fn has_internal_type(&self, name: &java::lang::String) -> bool { self.internal_types()?.stream().anyMatch(|f| f.get_name().endsWith(name)) }
	fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference { JavassistUtils::solve_method(name, arguments_types, static_only, self.type_solver, self, self.ct_class) }
}

impl crate::com::github::javaparser::resolution::declarations::resolved_record_declaration::ResolvedRecordDeclaration for JavassistRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration for JavassistRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for JavassistRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavassistRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavassistRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for JavassistRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for JavassistRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier for JavassistRecordDeclaration {}

impl crate::com::github::javaparser::symbolsolver::core::resolution::method_usage_resolution_capability::MethodUsageResolutionCapability for JavassistRecordDeclaration {}

impl crate::com::github::javaparser::symbolsolver::core::resolution::symbol_resolution_capability::SymbolResolutionCapability for JavassistRecordDeclaration {}

impl crate::com::github::javaparser::resolution::logic::method_resolution_capability::MethodResolutionCapability for JavassistRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration for JavassistRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for JavassistRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavassistRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavassistRecordDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for JavassistRecordDeclaration {}