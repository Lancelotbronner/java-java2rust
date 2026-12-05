use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration;
use javaparser_core::com::github::javaparser::ast::body::annotation_member_declaration::AnnotationMemberDeclaration;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::*;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration;
use java::lang::annotation::Inherited;
use java::util::*;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
pub trait JavaParserAnnotationDeclaration: AbstractTypeDeclaration {
	fn get_ancestors(&self, accept_incomplete_list: bool) -> List;
	fn internal_types(&self) -> Set;
	fn get_all_fields(&self) -> List;
	fn get_declared_methods(&self) -> Set;
	fn is_assignable_by(&self, r#type: &ResolvedType) -> bool;
	fn is_assignable_by(&self, other: &ResolvedReferenceTypeDeclaration) -> bool;
	fn has_directly_annotation(&self, canonical_name: &String) -> bool;
	/*
	     * Returns a set of the declared annotation on this type
	     */
	fn get_declared_annotations(&self) -> Set;
	fn get_package_name(&self) -> String;
	fn get_class_name(&self) -> String;
	fn get_qualified_name(&self) -> String;
	fn get_name(&self) -> String;
	/// Annotation declarations cannot have type parameters and hence this method always returns an empty list.
	/// @return An empty list.
	fn get_type_parameters(&self) -> List;
	fn container_type(&self) -> Optional;
	fn get_annotation_members(&self) -> List;
	fn get_constructors(&self) -> List;
	fn is_inheritable(&self) -> bool;
	fn to_ast(&self) -> Optional;
}

pub struct JavaParserAnnotationDeclaration {
	base: AbstractTypeDeclaration,
	wrapped_node: AnnotationDeclaration,
	type_solver: TypeSolver,
	java_parser_type_adapter: JavaParserTypeAdapter,
}

impl AbstractTypeDeclaration for JavaParserAnnotationDeclaration {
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

impl JavaParserAnnotationDeclaration for JavaParserAnnotationDeclaration {
	fn get_ancestors(&self, accept_incomplete_list: bool) -> List {
		let ancestors: List = ArrayList::new();
		ancestors.add(ReferenceTypeImpl::new(&self.type_solver.solve_type("java.lang.annotation.Annotation")?));
		return ancestors;
	}
	fn internal_types(&self) -> Set { self.java_parser_type_adapter.internal_types() }
	fn get_all_fields(&self) -> List { self.wrapped_node.get_fields().stream().flatMap(|field| field.get_variables().stream()).map(|var| JavaParserFieldDeclaration::new(var, self.type_solver)).collect(&Collectors::toList()) }
	fn get_declared_methods(&self) -> Set {
		// TODO #1838
		return Err(UnsupportedOperationException::new());
	}
	fn is_assignable_by(&self, r#type: &ResolvedType) -> bool {
		// TODO #1836
		return Err(UnsupportedOperationException::new());
	}
	fn is_assignable_by(&self, r#type: &ResolvedType) -> bool {
		// TODO #1836
		return Err(UnsupportedOperationException::new());
	}
	fn has_directly_annotation(&self, canonical_name: &String) -> bool { AstResolutionUtils::has_directly_annotation(self.wrapped_node, self.type_solver, canonical_name)? }
	/*
	     * Returns a set of the declared annotation on this type
	     */
	fn get_declared_annotations(&self) -> Set { self.java_parser_type_adapter.get_declared_annotations() }
	fn get_package_name(&self) -> String { AstResolutionUtils::get_package_name(self.wrapped_node) }
	fn get_class_name(&self) -> String { AstResolutionUtils::get_class_name("", self.wrapped_node) }
	fn get_qualified_name(&self) -> String {
		let container_name: String = AstResolutionUtils::container_name(&self.wrapped_node.get_parent_node().orElse(null));
		if container_name.isEmpty() {
			return self.wrapped_node.get_name().get_id();
		}
		return container_name + "." + self.wrapped_node.get_name();
	}
	fn get_name(&self) -> String { self.wrapped_node.get_name().get_id() }
	/// Annotation declarations cannot have type parameters and hence this method always returns an empty list.
	/// @return An empty list.
	fn get_type_parameters(&self) -> List { Collections::emptyList() }
	fn container_type(&self) -> Optional {
		// TODO #1841
		return Err(UnsupportedOperationException::new("containerType is not supported for " + self.getClass().getCanonicalName()));
	}
	fn get_annotation_members(&self) -> List { self.wrapped_node.get_members().stream().filter(|m| java::lang::instance_of::<AnnotationMemberDeclaration>(m)).map(|m| JavaParserAnnotationMemberDeclaration::new(m as AnnotationMemberDeclaration, self.type_solver)).collect(&Collectors::toList()) }
	fn get_constructors(&self) -> List { Collections::emptyList() }
	fn is_inheritable(&self) -> bool { self.wrapped_node.get_annotation_by_class(java::lang::class_of::<Inherited>()).isPresent() }
	fn to_ast(&self) -> Optional { Optional::of(self.wrapped_node) }
}

impl JavaParserAnnotationDeclaration {
	pub fn new(wrapped_node: &AnnotationDeclaration, type_solver: &TypeSolver) -> JavaParserAnnotationDeclaration {
		let mut self_ = JavaParserAnnotationDeclaration {
			base: AbstractTypeDeclaration::new(),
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

impl ResolvedAnnotationDeclaration for JavaParserAnnotationDeclaration {}

impl ResolvedReferenceTypeDeclaration for JavaParserAnnotationDeclaration {}

impl ResolvedTypeDeclaration for JavaParserAnnotationDeclaration {}

impl ResolvedDeclaration for JavaParserAnnotationDeclaration {}

impl AssociableToAST for JavaParserAnnotationDeclaration {}

impl ResolvedTypeParametrizable for JavaParserAnnotationDeclaration {}

impl ResolvedReferenceTypeDeclaration for JavaParserAnnotationDeclaration {}

impl ResolvedTypeDeclaration for JavaParserAnnotationDeclaration {}

impl ResolvedDeclaration for JavaParserAnnotationDeclaration {}

impl AssociableToAST for JavaParserAnnotationDeclaration {}

impl ResolvedTypeParametrizable for JavaParserAnnotationDeclaration {}