use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration;
use javaparser_core::com::github::javaparser::ast::body::annotation_member_declaration::AnnotationMemberDeclaration;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration;
use java::lang::annotation::Inherited;
use java::util;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
pub trait JavaParserAnnotationDeclaration: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration {
	fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List;
	fn internal_types(&self) -> java::util::Set;
	fn get_all_fields(&self) -> java::util::List;
	fn get_declared_methods(&self) -> java::util::Set;
	fn is_assignable_by(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool;
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool;
	fn has_directly_annotation(&self, canonical_name: &java::lang::String) -> bool;
	/*
	     * Returns a set of the declared annotation on this type
	     */
	fn get_declared_annotations(&self) -> java::util::Set;
	fn get_package_name(&self) -> java::lang::String;
	fn get_class_name(&self) -> java::lang::String;
	fn get_qualified_name(&self) -> java::lang::String;
	fn get_name(&self) -> java::lang::String;
	/// Annotation declarations cannot have type parameters and hence this method always returns an empty list.
	/// @return An empty list.
	fn get_type_parameters(&self) -> java::util::List;
	fn container_type(&self) -> java::util::Optional;
	fn get_annotation_members(&self) -> java::util::List;
	fn get_constructors(&self) -> java::util::List;
	fn is_inheritable(&self) -> bool;
	fn to_ast(&self) -> java::util::Optional;
}

pub struct JavaParserAnnotationDeclaration {
	base: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration,
	wrapped_node: javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	java_parser_type_adapter: crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_type_adapter::JavaParserTypeAdapter,
}

impl crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration for JavaParserAnnotationDeclaration {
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

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_annotation_declaration::JavaParserAnnotationDeclaration for JavaParserAnnotationDeclaration {
	fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List {
		let ancestors: List = ArrayList::new();
		ancestors.add(ReferenceTypeImpl::new(&self.type_solver.solve_type("java.lang.annotation.Annotation")?));
		return ancestors;
	}
	fn internal_types(&self) -> java::util::Set { self.java_parser_type_adapter.internal_types() }
	fn get_all_fields(&self) -> java::util::List { self.wrapped_node.get_fields().stream().flatMap(|field| field.get_variables().stream()).map(|var| JavaParserFieldDeclaration::new(var, self.type_solver)).collect(&Collectors::toList()) }
	fn get_declared_methods(&self) -> java::util::Set {
		// TODO #1838
		return Err(UnsupportedOperationException::new());
	}
	fn is_assignable_by(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		// TODO #1836
		return Err(UnsupportedOperationException::new());
	}
	fn is_assignable_by(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		// TODO #1836
		return Err(UnsupportedOperationException::new());
	}
	fn has_directly_annotation(&self, canonical_name: &java::lang::String) -> bool { AstResolutionUtils::has_directly_annotation(self.wrapped_node, self.type_solver, canonical_name)? }
	/*
	     * Returns a set of the declared annotation on this type
	     */
	fn get_declared_annotations(&self) -> java::util::Set { self.java_parser_type_adapter.get_declared_annotations() }
	fn get_package_name(&self) -> java::lang::String { AstResolutionUtils::get_package_name(self.wrapped_node) }
	fn get_class_name(&self) -> java::lang::String { AstResolutionUtils::get_class_name("", self.wrapped_node) }
	fn get_qualified_name(&self) -> java::lang::String {
		let container_name: String = AstResolutionUtils::container_name(&self.wrapped_node.get_parent_node().orElse(null));
		if container_name.isEmpty() {
			return self.wrapped_node.get_name().get_id();
		}
		return container_name + "." + self.wrapped_node.get_name();
	}
	fn get_name(&self) -> java::lang::String { self.wrapped_node.get_name().get_id() }
	/// Annotation declarations cannot have type parameters and hence this method always returns an empty list.
	/// @return An empty list.
	fn get_type_parameters(&self) -> java::util::List { Collections::emptyList() }
	fn container_type(&self) -> java::util::Optional {
		// TODO #1841
		return Err(UnsupportedOperationException::new("containerType is not supported for " + self.getClass().getCanonicalName()));
	}
	fn get_annotation_members(&self) -> java::util::List { self.wrapped_node.get_members().stream().filter(|m| java::lang::instance_of::<AnnotationMemberDeclaration>(m)).map(|m| JavaParserAnnotationMemberDeclaration::new(m as AnnotationMemberDeclaration, self.type_solver)).collect(&Collectors::toList()) }
	fn get_constructors(&self) -> java::util::List { Collections::emptyList() }
	fn is_inheritable(&self) -> bool { self.wrapped_node.get_annotation_by_class(java::lang::class_of::<Inherited>()).isPresent() }
	fn to_ast(&self) -> java::util::Optional { Optional::of(self.wrapped_node) }
}

impl JavaParserAnnotationDeclaration {
	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_annotation_declaration::JavaParserAnnotationDeclaration {
		let mut self_ = JavaParserAnnotationDeclaration {
			base: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration::new(),
			wrapped_node: null,
			type_solver: null,
			java_parser_type_adapter: null,
		};

		self_.wrappedNode = wrapped_node;
		self_.typeSolver = type_solver;
		self_.javaParserTypeAdapter = JavaParserTypeAdapter::new(wrapped_node, type_solver);
		self_
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_annotation_declaration::ResolvedAnnotationDeclaration for JavaParserAnnotationDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration for JavaParserAnnotationDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for JavaParserAnnotationDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavaParserAnnotationDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavaParserAnnotationDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for JavaParserAnnotationDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration for JavaParserAnnotationDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for JavaParserAnnotationDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavaParserAnnotationDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavaParserAnnotationDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for JavaParserAnnotationDeclaration {}