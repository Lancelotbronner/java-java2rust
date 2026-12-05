use crate::com::github::javaparser::symbolsolver::javassistmodel::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use javaparser_core::com::github::javaparser::resolution::declarations::*;
use javaparser_core::com::github::javaparser::resolution::logic::method_resolution_capability::MethodResolutionCapability;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::core::resolution::method_usage_resolution_capability::MethodUsageResolutionCapability;
use crate::com::github::javaparser::symbolsolver::core::resolution::symbol_resolution_capability::SymbolResolutionCapability;
use crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration;
use crate::com::github::javaparser::symbolsolver::resolution::symbol_solver::SymbolSolver;
use java::util::Arrays;
use java::util::List;
use java::util::Optional;
use java::util::Set;
use java::util::stream::Collectors;
// use javassist::CtClass;  // no such package in this run
// use javassist::CtField;  // no such package in this run
// use javassist::bytecode::AccessFlag;  // no such package in this run

/// @author Federico Tomassetti
pub trait JavassistEnumDeclaration: AbstractTypeDeclaration {
	fn access_specifier(&self) -> AccessSpecifier;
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
	fn has_directly_annotation(&self, canonical_name: &String) -> bool;
	fn get_name(&self) -> String;
	fn get_type_parameters(&self) -> List;
	fn container_type(&self) -> Optional;
	fn solve_method(&self, name: &String, arguments_types: &List, static_only: bool) -> SymbolReference;
	fn solve_method_as_usage(&self, name: &String, arguments_types: &List, invokation_context: &Context, type_parameter_values: &List) -> Optional;
	fn internal_types(&self) -> Set;
	fn get_internal_type(&self, name: &String) -> ResolvedReferenceTypeDeclaration;
	fn has_internal_type(&self, name: &String) -> bool;
	fn solve_symbol(&self, name: &String, type_solver: &TypeSolver) -> SymbolReference;
	fn solve_symbol_for_f_q_n(&self, symbol_name: &String, fqn: &String) -> SymbolReference;
	fn get_interface_f_q_ns(&self) -> &[String];
	fn get_enum_constants(&self) -> List;
	fn get_constructors(&self) -> List;
	fn to_string(&self) -> String;
}

pub struct JavassistEnumDeclaration {
	base: AbstractTypeDeclaration,
	ct_class: /* Java */ CtClass,
	type_solver: TypeSolver,
	javassist_type_declaration_adapter: JavassistTypeDeclarationAdapter,
}

impl AbstractTypeDeclaration for JavassistEnumDeclaration {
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

impl JavassistEnumDeclaration for JavassistEnumDeclaration {
	fn access_specifier(&self) -> AccessSpecifier { JavassistFactory::modifiers_to_access_level(&self.ct_class.get_modifiers()) }
	fn get_package_name(&self) -> String { self.ct_class.get_package_name() }
	fn get_class_name(&self) -> String {
		let name: String = self.ct_class.get_name().replace('$', '.');
		if self.get_package_name() != null {
			return name.substring(self.get_package_name().length() + 1);
		}
		return name;
	}
	fn get_qualified_name(&self) -> String { self.ct_class.get_name().replace('$', '.') }
	fn get_ancestors(&self, accept_incomplete_list: bool) -> List { self.javassist_type_declaration_adapter.get_ancestors(accept_incomplete_list)? }
	fn get_field(&self, name: &String) -> ResolvedFieldDeclaration {
		let field: Optional = self.javassist_type_declaration_adapter.get_declared_fields().stream().filter(|f| f.get_name().equals(name)).findFirst();
		return field.orElseThrow(|| RuntimeException::new("Field " + name + " does not exist in " + self.ct_class.get_name() + "."));
	}
	fn has_field(&self, name: &String) -> bool { self.javassist_type_declaration_adapter.get_declared_fields().stream().anyMatch(|f| f.get_name().equals(name)) }
	fn get_all_fields(&self) -> List { self.javassist_type_declaration_adapter.get_declared_fields() }
	fn get_declared_methods(&self) -> Set { self.javassist_type_declaration_adapter.get_declared_methods() }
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
	fn is_assignable_by(&self, r#type: &ResolvedType) -> bool { self.javassist_type_declaration_adapter.is_assignable_by(r#type) }
	fn is_assignable_by(&self, r#type: &ResolvedType) -> bool { self.javassist_type_declaration_adapter.is_assignable_by(r#type) }
	fn has_directly_annotation(&self, canonical_name: &String) -> bool { self.ct_class.has_annotation(canonical_name) }
	fn get_name(&self) -> String {
		let name_elements: [String; _] = self.ct_class.get_simple_name().replace('$', '.').split("\\.");
		return name_elements[name_elements.length - 1];
	}
	fn get_type_parameters(&self) -> List { self.javassist_type_declaration_adapter.get_type_parameters()? }
	fn container_type(&self) -> Optional { self.javassist_type_declaration_adapter.container_type()? }
	fn solve_method(&self, name: &String, arguments_types: &List, static_only: bool) -> SymbolReference { JavassistUtils::solve_method(name, arguments_types, static_only, self.type_solver, self, self.ct_class) }
	fn solve_method_as_usage(&self, name: &String, arguments_types: &List, invokation_context: &Context, type_parameter_values: &List) -> Optional { JavassistUtils::solve_method_as_usage(name, arguments_types, self.type_solver, invokation_context, type_parameter_values, self, self.ct_class) }
	fn internal_types(&self) -> Set { self.javassist_type_declaration_adapter.internal_types()? }
	fn get_internal_type(&self, name: &String) -> ResolvedReferenceTypeDeclaration {
		/* 
	        The name of the ReferenceTypeDeclaration could be composed on the internal class and the outer class, e.g. A$B. That's why we search the internal type in the ending part.
	        In case the name is composed of the internal type only, i.e. f.getName() returns B, it will also works.
	         */
		let r#type: Optional = self.internal_types()?.stream().filter(|f| f.get_name().endsWith(name)).findFirst();
		return r#type.orElseThrow(|| UnsolvedSymbolException::new("Internal type not found: " + name));
	}
	fn has_internal_type(&self, name: &String) -> bool { self.internal_types()?.stream().anyMatch(|f| f.get_name().endsWith(name)) }
	fn solve_symbol(&self, name: &String, type_solver: &TypeSolver) -> SymbolReference {
		for field in self.ct_class.get_declared_fields() {
			if field.get_name().equals(name) {
				return SymbolReference::solved(JavassistFieldDeclaration::new(field, type_solver));
			}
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
	fn solve_symbol_for_f_q_n(&self, symbol_name: &String, fqn: &String) -> SymbolReference {
		if fqn == null {
			return SymbolReference::unsolved();
		}
		let fqn_type_declaration: ResolvedReferenceTypeDeclaration = self.type_solver.solve_type(fqn)?;
		return SymbolSolver::new(self.type_solver).solve_symbol_in_type(fqn_type_declaration, symbol_name);
	}
	fn get_interface_f_q_ns(&self) -> &[String] { self.ct_class.get_class_file().get_interfaces() }
	fn get_enum_constants(&self) -> List { Arrays::stream(&self.ct_class.get_fields()).filter(|f| (f.get_field_info2().get_access_flags() & AccessFlag.ENUM) != 0).map(|f| JavassistEnumConstantDeclaration::new(f, self.type_solver)).collect(&Collectors::toList()) }
	fn get_constructors(&self) -> List { self.javassist_type_declaration_adapter.get_constructors() }
	fn to_string(&self) -> String { self.getClass().getSimpleName() + "{" + "ctClass=" + self.ct_class.get_name() + ", typeSolver=" + self.type_solver + '}' }
}

impl ResolvedEnumDeclaration for JavassistEnumDeclaration {}

impl ResolvedReferenceTypeDeclaration for JavassistEnumDeclaration {}

impl ResolvedTypeDeclaration for JavassistEnumDeclaration {}

impl ResolvedDeclaration for JavassistEnumDeclaration {}

impl AssociableToAST for JavassistEnumDeclaration {}

impl ResolvedTypeParametrizable for JavassistEnumDeclaration {}

impl HasAccessSpecifier for JavassistEnumDeclaration {}

impl MethodResolutionCapability for JavassistEnumDeclaration {}

impl MethodUsageResolutionCapability for JavassistEnumDeclaration {}

impl SymbolResolutionCapability for JavassistEnumDeclaration {}

impl ResolvedReferenceTypeDeclaration for JavassistEnumDeclaration {}

impl ResolvedTypeDeclaration for JavassistEnumDeclaration {}

impl ResolvedDeclaration for JavassistEnumDeclaration {}

impl AssociableToAST for JavassistEnumDeclaration {}

impl ResolvedTypeParametrizable for JavassistEnumDeclaration {}