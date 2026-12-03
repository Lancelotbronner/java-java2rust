use javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demandParentNode;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
use javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration;
use java::util;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
pub trait JavaParserTypeParameter: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration {
	fn get_declared_methods(&self) -> java::util::Set;
	fn solve_method(&self, name: &java::lang::String, parameter_types: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn equals(&self, o: &java::lang::Object) -> bool;
	fn hash_code(&self) -> i32;
	fn get_name(&self) -> java::lang::String;
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool;
	fn get_container_qualified_name(&self) -> java::lang::String;
	fn get_container_id(&self) -> java::lang::String;
	fn get_container(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable;
	fn get_qualified_name(&self) -> java::lang::String;
	fn get_bounds(&self) -> java::util::List;
	fn to_bound(&self, class_or_interface_type: &javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::Bound;
	fn get_context(&self) -> javaparser_core::com::github::javaparser::resolution::context::Context;
	fn get_usage(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
	fn is_assignable_by(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool;
	fn get_field(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration;
	fn has_field(&self, name: &java::lang::String) -> bool;
	fn get_all_fields(&self) -> java::util::List;
	fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List;
	fn is_type_parameter(&self) -> bool;
	fn as_type_parameter(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
	fn has_directly_annotation(&self, canonical_name: &java::lang::String) -> bool;
	fn get_type_parameters(&self) -> java::util::List;
	/// Returns the JavaParser node associated with this JavaParserTypeParameter.
	/// @return A visitable JavaParser node wrapped by this object.
	fn get_wrapped_node(&self) -> javaparser_core::com::github::javaparser::ast::r#type::type_parameter::TypeParameter;
	fn to_string(&self) -> java::lang::String;
	fn container_type(&self) -> java::util::Optional;
	fn get_constructors(&self) -> java::util::List;
	fn object(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
	fn to_ast(&self) -> java::util::Optional;
}

pub struct JavaParserTypeParameter {
	base: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration,
	wrapped_node: javaparser_core::com::github::javaparser::ast::r#type::type_parameter::TypeParameter,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration for JavaParserTypeParameter {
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

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_type_parameter::JavaParserTypeParameter for JavaParserTypeParameter {
	fn get_declared_methods(&self) -> java::util::Set { Collections::emptySet() }
	fn solve_method(&self, name: &java::lang::String, parameter_types: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference { self.get_context()?.solve_method(name, parameter_types, false) }
	fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if !(java::lang::instance_of::<JavaParserTypeParameter>(o)) {
			return false;
		}
		let that: JavaParserTypeParameter = o as JavaParserTypeParameter;
		return self.wrapped_node != null && self.wrapped_node.equals(that.wrappedNode);
	}
	fn hash_code(&self) -> i32 {
		let mut result: i32 = if self.wrapped_node != null { self.wrapped_node.hash_code() } else { 0 };
		result = 31 * result + (if self.type_solver != null { self.type_solver.hashCode() } else { 0 });
		return result;
	}
	fn get_name(&self) -> java::lang::String { self.wrapped_node.get_name().get_id() }
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool { self.is_assignable_by(ReferenceTypeImpl::new(other))? }
	fn get_container_qualified_name(&self) -> java::lang::String {
		let container: ResolvedTypeParametrizable = self.get_container()?;
		if java::lang::instance_of::<ResolvedReferenceTypeDeclaration>(container) {
			return (container as ResolvedReferenceTypeDeclaration).get_qualified_name();
		}
		if java::lang::instance_of::<JavaParserConstructorDeclaration>(container) {
			return (container as JavaParserConstructorDeclaration).get_qualified_signature();
		}
		return (container as JavaParserMethodDeclaration).get_qualified_signature();
	}
	fn get_container_id(&self) -> java::lang::String {
		let container: ResolvedTypeParametrizable = self.get_container()?;
		if java::lang::instance_of::<ResolvedReferenceTypeDeclaration>(container) {
			return (container as ResolvedReferenceTypeDeclaration).get_id();
		}
		if java::lang::instance_of::<JavaParserConstructorDeclaration>(container) {
			return (container as JavaParserConstructorDeclaration).get_qualified_signature();
		}
		return (container as JavaParserMethodDeclaration).get_qualified_signature();
	}
	fn get_container(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable {
		let parent_node: Node = javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(self.wrapped_node);
		if java::lang::instance_of::<ClassOrInterfaceDeclaration>(parent_node) {
			let jp_type_declaration: ClassOrInterfaceDeclaration = parent_node as ClassOrInterfaceDeclaration;
			return JavaParserFacade::get(self.type_solver).get_type_declaration(jp_type_declaration);
		}
		if java::lang::instance_of::<RecordDeclaration>(parent_node) {
			let jp_record_declaration: RecordDeclaration = parent_node as RecordDeclaration;
			return JavaParserFacade::get(self.type_solver).get_type_declaration(jp_record_declaration);
		}
		if java::lang::instance_of::<ConstructorDeclaration>(parent_node) {
			let jp_constructor_declaration: ConstructorDeclaration = parent_node as ConstructorDeclaration;
			let jp_type_declaration: Optional = jp_constructor_declaration.find_ancestor(java::lang::class_of::<ClassOrInterfaceDeclaration>());
			if jp_type_declaration.isPresent() {
				let type_declaration: ResolvedReferenceTypeDeclaration = JavaParserFacade::get(self.type_solver).get_type_declaration(&jp_type_declaration.get());
				if type_declaration.is_class() {
					return JavaParserConstructorDeclaration::new(&type_declaration.as_class()?, jp_constructor_declaration, self.type_solver);
				}
			}
		} else {
			let jp_method_declaration: MethodDeclaration = parent_node as MethodDeclaration;
			return JavaParserMethodDeclaration::new(jp_method_declaration, self.type_solver);
		}
		return Err(UnsupportedOperationException::new());
	}
	fn get_qualified_name(&self) -> java::lang::String { String::format("%s.%s", &self.get_container_qualified_name()?, &self.get_name()) }
	fn get_bounds(&self) -> java::util::List { self.wrapped_node.get_type_bound().stream().map(|ast_b| self.to_bound(ast_b, self.type_solver)).collect(&Collectors::toList()) }
	fn to_bound(&self, class_or_interface_type: &javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::Bound {
		let r#type: ResolvedType = JavaParserFacade::get(type_solver).convert_to_usage(class_or_interface_type);
		return Bound::extends_bound(r#type);
	}
	fn get_context(&self) -> javaparser_core::com::github::javaparser::resolution::context::Context {
		return Err(UnsupportedOperationException::new());
	}
	fn get_usage(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new());
	}
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool { self.is_assignable_by(ReferenceTypeImpl::new(other))? }
	fn get_field(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration {
		return Err(UnsupportedOperationException::new());
	}
	fn has_field(&self, name: &java::lang::String) -> bool { false }
	fn get_all_fields(&self) -> java::util::List { ArrayList::new() }
	fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List {
		return Err(UnsupportedOperationException::new());
	}
	fn is_type_parameter(&self) -> bool { true }
	fn as_type_parameter(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration { self }
	fn has_directly_annotation(&self, canonical_name: &java::lang::String) -> bool {
		return Err(UnsupportedOperationException::new());
	}
	fn get_type_parameters(&self) -> java::util::List { Collections::emptyList() }
	/// Returns the JavaParser node associated with this JavaParserTypeParameter.
	/// @return A visitable JavaParser node wrapped by this object.
	fn get_wrapped_node(&self) -> javaparser_core::com::github::javaparser::ast::r#type::type_parameter::TypeParameter { self.wrapped_node }
	fn to_string(&self) -> java::lang::String { "JPTypeParameter(" + self.wrapped_node.get_name() + ", bounds=" + self.wrapped_node.get_type_bound() + ")" }
	fn container_type(&self) -> java::util::Optional {
		let container: ResolvedTypeParametrizable = self.get_container()?;
		if java::lang::instance_of::<ResolvedReferenceTypeDeclaration>(container) {
			return Optional::of(container as ResolvedReferenceTypeDeclaration);
		}
		return Optional::empty();
	}
	fn get_constructors(&self) -> java::util::List { Collections::emptyList() }
	fn object(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType { ReferenceTypeImpl::new(&self.type_solver.get_solved_java_lang_object()?) }
	fn to_ast(&self) -> java::util::Optional { Optional::of(self.wrapped_node) }
}

impl JavaParserTypeParameter {
	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::r#type::type_parameter::TypeParameter, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_type_parameter::JavaParserTypeParameter {
		let mut self_ = JavaParserTypeParameter {
			base: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration::new(),
			wrapped_node: null,
			type_solver: null,
		};

		self_.wrappedNode = wrapped_node;
		self_.typeSolver = type_solver;
		self_
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration for JavaParserTypeParameter {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for JavaParserTypeParameter {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavaParserTypeParameter {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavaParserTypeParameter {}

impl crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration for JavaParserTypeParameter {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for JavaParserTypeParameter {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavaParserTypeParameter {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavaParserTypeParameter {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for JavaParserTypeParameter {}