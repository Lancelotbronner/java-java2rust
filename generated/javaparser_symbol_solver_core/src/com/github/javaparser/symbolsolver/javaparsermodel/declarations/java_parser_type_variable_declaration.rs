use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use javaparser_core::com::github::javaparser::ast::r#type::type_parameter::TypeParameter;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use javaparser_core::com::github::javaparser::resolution::declarations;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration;
use java::util;

/// @author Federico Tomassetti
pub trait JavaParserTypeVariableDeclaration: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration {
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool;
	fn get_package_name(&self) -> java::lang::String;
	fn get_class_name(&self) -> java::lang::String;
	fn get_qualified_name(&self) -> java::lang::String;
	fn get_context(&self) -> javaparser_core::com::github::javaparser::resolution::context::Context;
	fn to_string(&self) -> java::lang::String;
	fn solve_method(&self, name: &java::lang::String, parameter_types: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn get_usage(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
	fn is_assignable_by(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool;
	fn is_type_parameter(&self) -> bool;
	fn get_field(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration;
	fn has_field(&self, name: &java::lang::String) -> bool;
	fn get_all_fields(&self) -> java::util::List;
	fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List;
	fn get_declared_methods(&self) -> java::util::Set;
	fn get_name(&self) -> java::lang::String;
	fn is_type(&self) -> bool;
	fn has_directly_annotation(&self, canonical_name: &java::lang::String) -> bool;
	fn is_class(&self) -> bool;
	fn is_interface(&self) -> bool;
	fn get_type_parameters(&self) -> java::util::List;
	fn as_type_parameter(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
	/// Returns the JavaParser node associated with this JavaParserTypeVariableDeclaration.
	/// @return A visitable JavaParser node wrapped by this object.
	fn get_wrapped_node(&self) -> javaparser_core::com::github::javaparser::ast::r#type::type_parameter::TypeParameter;
	fn container_type(&self) -> java::util::Optional;
	fn get_constructors(&self) -> java::util::List;
	fn to_ast(&self) -> java::util::Optional;
}

pub struct JavaParserTypeVariableDeclaration {
	base: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration,
	wrapped_node: javaparser_core::com::github::javaparser::ast::r#type::type_parameter::TypeParameter,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration for JavaParserTypeVariableDeclaration {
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

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_type_variable_declaration::JavaParserTypeVariableDeclaration for JavaParserTypeVariableDeclaration {
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool { self.is_assignable_by(ReferenceTypeImpl::new(other))? }
	fn get_package_name(&self) -> java::lang::String { AstResolutionUtils::get_package_name(self.wrapped_node) }
	fn get_class_name(&self) -> java::lang::String { AstResolutionUtils::get_class_name("", self.wrapped_node) }
	fn get_qualified_name(&self) -> java::lang::String { self.get_name() }
	fn get_context(&self) -> javaparser_core::com::github::javaparser::resolution::context::Context {
		return Err(UnsupportedOperationException::new());
	}
	fn to_string(&self) -> java::lang::String { "JavaParserTypeVariableDeclaration{" + self.wrapped_node.get_name() + '}' }
	fn solve_method(&self, name: &java::lang::String, parameter_types: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return Err(UnsupportedOperationException::new());
	}
	fn get_usage(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new());
	}
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool { self.is_assignable_by(ReferenceTypeImpl::new(other))? }
	fn is_type_parameter(&self) -> bool { true }
	fn get_field(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration {
		return Err(UnsupportedOperationException::new());
	}
	fn has_field(&self, name: &java::lang::String) -> bool { false }
	fn get_all_fields(&self) -> java::util::List { ArrayList::new() }
	fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List {
		if self.wrapped_node.get_type_bound().is_empty() {
			// https://docs.oracle.com/javase/specs/jls/se8/html/jls-4.html#jls-4.4
			return Collections::singletonList(ReferenceTypeImpl::new(&self.type_solver.get_solved_java_lang_object()?));
		}
		let ancestors: List = ArrayList::new();
		for r#type in self.wrapped_node.get_type_bound() {
			let r0 = 'try0: {
				let resolved_type: ResolvedType = JavaParserFacade::get(self.type_solver).convert_to_usage(r#type);
				ancestors.add(&match resolved_type.as_reference_type() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				});
				break 'try0 Ok(());
			};
			match r0 {
				Err(e) if java::lang::instance_of::<UnsolvedSymbolException>(e) => {
					if !accept_incomplete_list {
						// Only throw if an incomplete ancestor list is unacceptable.
						break 'try0 Err(e);
					}
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		return ancestors;
	}
	fn get_declared_methods(&self) -> java::util::Set { Collections::emptySet() }
	fn get_name(&self) -> java::lang::String { self.wrapped_node.get_name().get_id() }
	fn is_type(&self) -> bool { true }
	fn has_directly_annotation(&self, canonical_name: &java::lang::String) -> bool {
		return Err(UnsupportedOperationException::new());
	}
	fn is_class(&self) -> bool { false }
	fn is_interface(&self) -> bool { false }
	fn get_type_parameters(&self) -> java::util::List { Collections::emptyList() }
	fn as_type_parameter(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration { JavaParserTypeParameter::new(self.wrappedNode, self.type_solver) }
	/// Returns the JavaParser node associated with this JavaParserTypeVariableDeclaration.
	/// @return A visitable JavaParser node wrapped by this object.
	fn get_wrapped_node(&self) -> javaparser_core::com::github::javaparser::ast::r#type::type_parameter::TypeParameter { self.wrapped_node }
	fn container_type(&self) -> java::util::Optional { self.as_type_parameter().container_type() }
	fn get_constructors(&self) -> java::util::List { Collections::emptyList() }
	fn to_ast(&self) -> java::util::Optional { Optional::of(self.wrapped_node) }
}

impl JavaParserTypeVariableDeclaration {
	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::r#type::type_parameter::TypeParameter, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_type_variable_declaration::JavaParserTypeVariableDeclaration {
		let mut self_ = JavaParserTypeVariableDeclaration {
			base: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration::new(),
			wrapped_node: null,
			type_solver: null,
		};

		self_.wrappedNode = wrapped_node;
		self_.typeSolver = type_solver;
		self_
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration for JavaParserTypeVariableDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for JavaParserTypeVariableDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavaParserTypeVariableDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavaParserTypeVariableDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for JavaParserTypeVariableDeclaration {}