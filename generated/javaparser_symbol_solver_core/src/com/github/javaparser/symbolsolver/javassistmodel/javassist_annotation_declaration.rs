use crate::com::github::javaparser::symbolsolver::javassistmodel::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::*;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration;
use java::lang::annotation::Inherited;
use java::util::Collections;
use java::util::List;
use java::util::Optional;
use java::util::Set;
use java::util::stream::Collectors;
use java::util::stream::Stream;
// use javassist::CtClass;  // no such package in this run

/// @author Malte Skoruppa
pub trait JavassistAnnotationDeclaration: AbstractTypeDeclaration {
	fn to_string(&self) -> String;
	fn get_package_name(&self) -> String;
	fn get_class_name(&self) -> String;
	fn get_qualified_name(&self) -> String;
	fn is_assignable_by(&self, r#type: &ResolvedType) -> bool;
	fn get_all_fields(&self) -> List;
	fn is_assignable_by(&self, other: &ResolvedReferenceTypeDeclaration) -> bool;
	fn get_ancestors(&self, accept_incomplete_list: bool) -> List;
	fn internal_types(&self) -> Set;
	fn get_declared_methods(&self) -> Set;
	fn has_directly_annotation(&self, canonical_name: &String) -> bool;
	fn get_name(&self) -> String;
	/// Annotation declarations cannot have type parameters and hence this method always returns an empty list.
	/// @return An empty list.
	fn get_type_parameters(&self) -> List;
	fn container_type(&self) -> Optional;
	fn get_constructors(&self) -> List;
	fn get_annotation_members(&self) -> List;
	fn is_inheritable(&self) -> bool;
}

pub struct JavassistAnnotationDeclaration {
	base: AbstractTypeDeclaration,
	ct_class: /* Java */ CtClass,
	type_solver: TypeSolver,
	javassist_type_declaration_adapter: JavassistTypeDeclarationAdapter,
}

impl AbstractTypeDeclaration for JavassistAnnotationDeclaration {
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

impl JavassistAnnotationDeclaration for JavassistAnnotationDeclaration {
	fn to_string(&self) -> String { self.getClass().getSimpleName() + "{" + "ctClass=" + self.ct_class.get_name() + ", typeSolver=" + self.type_solver + '}' }
	fn get_package_name(&self) -> String { self.ct_class.get_package_name() }
	fn get_class_name(&self) -> String {
		let qualified_name: String = self.get_qualified_name();
		if qualified_name.contains(".") {
			return qualified_name.substring(qualified_name.lastIndexOf(".") + 1, &qualified_name.length());
		}
		return qualified_name;
	}
	fn get_qualified_name(&self) -> String { self.ct_class.get_name().replace('$', '.') }
	fn is_assignable_by(&self, r#type: &ResolvedType) -> bool {
		// TODO #1836
		return Err(UnsupportedOperationException::new());
	}
	fn get_all_fields(&self) -> List { self.javassist_type_declaration_adapter.get_declared_fields() }
	fn is_assignable_by(&self, r#type: &ResolvedType) -> bool {
		// TODO #1836
		return Err(UnsupportedOperationException::new());
	}
	fn get_ancestors(&self, accept_incomplete_list: bool) -> List { self.javassist_type_declaration_adapter.get_ancestors(accept_incomplete_list)? }
	fn internal_types(&self) -> Set { self.javassist_type_declaration_adapter.internal_types()? }
	fn get_declared_methods(&self) -> Set {
		// TODO #1838
		return Err(UnsupportedOperationException::new());
	}
	fn has_directly_annotation(&self, canonical_name: &String) -> bool { self.ct_class.has_annotation(canonical_name) }
	fn get_name(&self) -> String { self.get_class_name() }
	/// Annotation declarations cannot have type parameters and hence this method always returns an empty list.
	/// @return An empty list.
	fn get_type_parameters(&self) -> List { Collections::emptyList() }
	fn container_type(&self) -> Optional {
		// TODO #1841
		return Err(UnsupportedOperationException::new("containerType() is not supported for " + self.getClass().getCanonicalName()));
	}
	fn get_constructors(&self) -> List { Collections::emptyList() }
	fn get_annotation_members(&self) -> List { Stream::of(&self.ct_class.get_declared_methods()).map(|m| JavassistAnnotationMemberDeclaration::new(m, self.type_solver)).collect(&Collectors::toList()) }
	fn is_inheritable(&self) -> bool {
		let r0 = 'try0: {
			return self.ct_class.get_annotation(java::lang::class_of::<Inherited>()) != null;
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<ClassNotFoundException>(e) => {
				return false;
			},
			Err(_) => {
				return false;
			},
			Ok(_) => {
				return self.ct_class.get_annotation(java::lang::class_of::<Inherited>()) != null;
			}
		}
	}
}

impl ResolvedAnnotationDeclaration for JavassistAnnotationDeclaration {}

impl ResolvedReferenceTypeDeclaration for JavassistAnnotationDeclaration {}

impl ResolvedTypeDeclaration for JavassistAnnotationDeclaration {}

impl ResolvedDeclaration for JavassistAnnotationDeclaration {}

impl AssociableToAST for JavassistAnnotationDeclaration {}

impl ResolvedTypeParametrizable for JavassistAnnotationDeclaration {}

impl ResolvedReferenceTypeDeclaration for JavassistAnnotationDeclaration {}

impl ResolvedTypeDeclaration for JavassistAnnotationDeclaration {}

impl ResolvedDeclaration for JavassistAnnotationDeclaration {}

impl AssociableToAST for JavassistAnnotationDeclaration {}

impl ResolvedTypeParametrizable for JavassistAnnotationDeclaration {}