use javaparser_core::com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration;
use javaparser_core::com::github::javaparser::resolution::logic::method_resolution_capability::MethodResolutionCapability;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use java::util::ArrayList;
use java::util::List;

/// A common ancestor for all ClassDeclarations.
/// @author Federico Tomassetti
pub trait AbstractClassDeclaration: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration {
	/// ///
	/// /// Public
	/// ///
	fn has_name(&self) -> bool;
	fn get_all_super_classes(&self) -> java::util::List;
	fn get_all_interfaces(&self) -> java::util::List;
	fn as_class(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration;
	/// ///
	/// /// Protected
	/// ///
	/// An implementation of the Object class.
	fn object(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
}

pub struct AbstractClassDeclaration {
	base: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration,
}

impl crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration for AbstractClassDeclaration {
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

impl crate::com::github::javaparser::symbolsolver::logic::abstract_class_declaration::AbstractClassDeclaration for AbstractClassDeclaration {
	/// ///
	/// /// Public
	/// ///
	fn has_name(&self) -> bool { self.get_qualified_name() != null }
	fn get_all_super_classes(&self) -> java::util::List {
		let superclasses: List = ArrayList::new();
		self.get_super_class().ifPresent(|super_class| {
			superclasses.add(super_class);
			superclasses.addAll(&super_class.get_all_classes_ancestors());
		});
		if superclasses.removeIf(ResolvedReferenceType::isJavaLangObject) {
			superclasses.add(&self.object());
		}
		return superclasses;
	}
	fn get_all_interfaces(&self) -> java::util::List {
		let interfaces: List = ArrayList::new();
		for interface_declaration in self.get_interfaces() {
			interfaces.add(interface_declaration);
			interfaces.addAll(&interface_declaration.get_all_interfaces_ancestors());
		}
		self.get_super_class().ifPresent(|super_class| {
			interfaces.addAll(&super_class.get_all_interfaces_ancestors());
		});
		return interfaces;
	}
	fn as_class(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration { self }
	/// ///
	/// /// Protected
	/// ///
	/// An implementation of the Object class.
	fn object(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType {}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration for AbstractClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration for AbstractClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for AbstractClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for AbstractClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for AbstractClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for AbstractClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for AbstractClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier for AbstractClassDeclaration {}

impl crate::com::github::javaparser::resolution::logic::method_resolution_capability::MethodResolutionCapability for AbstractClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration for AbstractClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for AbstractClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for AbstractClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for AbstractClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for AbstractClassDeclaration {}