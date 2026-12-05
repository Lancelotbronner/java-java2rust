use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demandParentNode;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
use javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::*;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration;
use java::util::*;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
pub trait JavaParserTypeParameter: AbstractTypeDeclaration {
	fn get_declared_methods(&self) -> Set;
	fn solve_method(&self, name: &String, parameter_types: &List) -> SymbolReference;
	fn equals(&self, o: &Object) -> bool;
	fn hash_code(&self) -> i32;
	fn get_name(&self) -> String;
	fn is_assignable_by(&self, other: &ResolvedReferenceTypeDeclaration) -> bool;
	fn get_container_qualified_name(&self) -> String;
	fn get_container_id(&self) -> String;
	fn get_container(&self) -> ResolvedTypeParametrizable;
	fn get_qualified_name(&self) -> String;
	fn get_bounds(&self) -> List;
	fn to_bound(&self, class_or_interface_type: &ClassOrInterfaceType, type_solver: &TypeSolver) -> Bound;
	fn get_context(&self) -> Context;
	fn get_usage(&self, node: &Node) -> ResolvedType;
	fn is_assignable_by(&self, r#type: &ResolvedType) -> bool;
	fn get_field(&self, name: &String) -> ResolvedFieldDeclaration;
	fn has_field(&self, name: &String) -> bool;
	fn get_all_fields(&self) -> List;
	fn get_ancestors(&self, accept_incomplete_list: bool) -> List;
	fn is_type_parameter(&self) -> bool;
	fn as_type_parameter(&self) -> ResolvedTypeParameterDeclaration;
	fn has_directly_annotation(&self, canonical_name: &String) -> bool;
	fn get_type_parameters(&self) -> List;
	/// Returns the JavaParser node associated with this JavaParserTypeParameter.
	/// @return A visitable JavaParser node wrapped by this object.
	fn get_wrapped_node(&self) -> javaparser_core::com::github::javaparser::ast::r#type::type_parameter::TypeParameter;
	fn to_string(&self) -> String;
	fn container_type(&self) -> Optional;
	fn get_constructors(&self) -> List;
	fn object(&self) -> ResolvedReferenceType;
	fn to_ast(&self) -> Optional;
}

pub struct JavaParserTypeParameter {
	base: AbstractTypeDeclaration,
	wrapped_node: javaparser_core::com::github::javaparser::ast::r#type::type_parameter::TypeParameter,
	type_solver: TypeSolver,
}

impl AbstractTypeDeclaration for JavaParserTypeParameter {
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

impl JavaParserTypeParameter for JavaParserTypeParameter {
	fn get_declared_methods(&self) -> Set { Collections::emptySet() }
	fn solve_method(&self, name: &String, parameter_types: &List) -> SymbolReference { self.get_context()?.solve_method(name, parameter_types, false) }
	fn equals(&self, o: &Object) -> bool {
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
	fn get_name(&self) -> String { self.wrapped_node.get_name().get_id() }
	fn is_assignable_by(&self, other: &ResolvedReferenceTypeDeclaration) -> bool { self.is_assignable_by(ReferenceTypeImpl::new(other))? }
	fn get_container_qualified_name(&self) -> String {
		let container: ResolvedTypeParametrizable = self.get_container()?;
		if java::lang::instance_of::<ResolvedReferenceTypeDeclaration>(container) {
			return (container as ResolvedReferenceTypeDeclaration).get_qualified_name();
		}
		if java::lang::instance_of::<JavaParserConstructorDeclaration>(container) {
			return (container as JavaParserConstructorDeclaration).get_qualified_signature();
		}
		return (container as JavaParserMethodDeclaration).get_qualified_signature();
	}
	fn get_container_id(&self) -> String {
		let container: ResolvedTypeParametrizable = self.get_container()?;
		if java::lang::instance_of::<ResolvedReferenceTypeDeclaration>(container) {
			return (container as ResolvedReferenceTypeDeclaration).get_id();
		}
		if java::lang::instance_of::<JavaParserConstructorDeclaration>(container) {
			return (container as JavaParserConstructorDeclaration).get_qualified_signature();
		}
		return (container as JavaParserMethodDeclaration).get_qualified_signature();
	}
	fn get_container(&self) -> ResolvedTypeParametrizable {
		let parent_node: Node = javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(self.wrapped_node);
		if java::lang::instance_of::<ClassOrInterfaceDeclaration>(parent_node) {
			let jp_type_declaration: ClassOrInterfaceDeclaration = parent_node as ClassOrInterfaceDeclaration;
			return JavaParserFacade::get(self.type_solver).get_type_declaration(jp_type_declaration);
		}
		if java::lang::instance_of::<javaparser_core::com::github::javaparser::ast::body::record_declaration::RecordDeclaration>(parent_node) {
			let jp_record_declaration: javaparser_core::com::github::javaparser::ast::body::record_declaration::RecordDeclaration = parent_node as javaparser_core::com::github::javaparser::ast::body::record_declaration::RecordDeclaration;
			return JavaParserFacade::get(self.type_solver).get_type_declaration(jp_record_declaration);
		}
		if java::lang::instance_of::<javaparser_core::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration>(parent_node) {
			let jp_constructor_declaration: javaparser_core::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration = parent_node as javaparser_core::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration;
			let jp_type_declaration: Optional = jp_constructor_declaration.find_ancestor(java::lang::class_of::<ClassOrInterfaceDeclaration>());
			if jp_type_declaration.isPresent() {
				let type_declaration: ResolvedReferenceTypeDeclaration = JavaParserFacade::get(self.type_solver).get_type_declaration(&jp_type_declaration.get());
				if type_declaration.is_class() {
					return JavaParserConstructorDeclaration::new(&type_declaration.as_class()?, jp_constructor_declaration, self.type_solver);
				}
			}
		} else {
			let jp_method_declaration: javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration = parent_node as javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration;
			return JavaParserMethodDeclaration::new(jp_method_declaration, self.type_solver);
		}
		return Err(UnsupportedOperationException::new());
	}
	fn get_qualified_name(&self) -> String { String::format("%s.%s", &self.get_container_qualified_name()?, &self.get_name()) }
	fn get_bounds(&self) -> List { self.wrapped_node.get_type_bound().stream().map(|ast_b| self.to_bound(ast_b, self.type_solver)).collect(&Collectors::toList()) }
	fn to_bound(&self, class_or_interface_type: &ClassOrInterfaceType, type_solver: &TypeSolver) -> Bound {
		let r#type: ResolvedType = JavaParserFacade::get(type_solver).convert_to_usage(class_or_interface_type);
		return Bound::extends_bound(r#type);
	}
	fn get_context(&self) -> Context {
		return Err(UnsupportedOperationException::new());
	}
	fn get_usage(&self, node: &Node) -> ResolvedType {
		return Err(UnsupportedOperationException::new());
	}
	fn is_assignable_by(&self, other: &ResolvedReferenceTypeDeclaration) -> bool { self.is_assignable_by(ReferenceTypeImpl::new(other))? }
	fn get_field(&self, name: &String) -> ResolvedFieldDeclaration {
		return Err(UnsupportedOperationException::new());
	}
	fn has_field(&self, name: &String) -> bool { false }
	fn get_all_fields(&self) -> List { ArrayList::new() }
	fn get_ancestors(&self, accept_incomplete_list: bool) -> List {
		return Err(UnsupportedOperationException::new());
	}
	fn is_type_parameter(&self) -> bool { true }
	fn as_type_parameter(&self) -> ResolvedTypeParameterDeclaration { self }
	fn has_directly_annotation(&self, canonical_name: &String) -> bool {
		return Err(UnsupportedOperationException::new());
	}
	fn get_type_parameters(&self) -> List { Collections::emptyList() }
	/// Returns the JavaParser node associated with this JavaParserTypeParameter.
	/// @return A visitable JavaParser node wrapped by this object.
	fn get_wrapped_node(&self) -> javaparser_core::com::github::javaparser::ast::r#type::type_parameter::TypeParameter { self.wrapped_node }
	fn to_string(&self) -> String { "JPTypeParameter(" + self.wrapped_node.get_name() + ", bounds=" + self.wrapped_node.get_type_bound() + ")" }
	fn container_type(&self) -> Optional {
		let container: ResolvedTypeParametrizable = self.get_container()?;
		if java::lang::instance_of::<ResolvedReferenceTypeDeclaration>(container) {
			return Optional::of(container as ResolvedReferenceTypeDeclaration);
		}
		return Optional::empty();
	}
	fn get_constructors(&self) -> List { Collections::emptyList() }
	fn object(&self) -> ResolvedReferenceType { ReferenceTypeImpl::new(&self.type_solver.get_solved_java_lang_object()?) }
	fn to_ast(&self) -> Optional { Optional::of(self.wrapped_node) }
}

impl JavaParserTypeParameter {
	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::r#type::type_parameter::TypeParameter, type_solver: &TypeSolver) -> JavaParserTypeParameter {
		let mut self_ = JavaParserTypeParameter {
			base: AbstractTypeDeclaration::new(),
			wrapped_node: null,
			type_solver: null,
		};

		self_.wrappedNode = wrapped_node;
		self_.typeSolver = type_solver;
		self_
	}
}

impl ResolvedTypeParameterDeclaration for JavaParserTypeParameter {}

impl ResolvedTypeDeclaration for JavaParserTypeParameter {}

impl ResolvedDeclaration for JavaParserTypeParameter {}

impl AssociableToAST for JavaParserTypeParameter {}

impl ResolvedReferenceTypeDeclaration for JavaParserTypeParameter {}

impl ResolvedTypeDeclaration for JavaParserTypeParameter {}

impl ResolvedDeclaration for JavaParserTypeParameter {}

impl AssociableToAST for JavaParserTypeParameter {}

impl ResolvedTypeParametrizable for JavaParserTypeParameter {}