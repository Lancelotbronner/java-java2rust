use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use javaparser_core::com::github::javaparser::ast::r#type::type_parameter::TypeParameter;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use javaparser_core::com::github::javaparser::resolution::declarations::*;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration;
use java::util::*;

/// @author Federico Tomassetti
pub trait JavaParserTypeVariableDeclaration: AbstractTypeDeclaration {
	fn is_assignable_by(&self, other: &ResolvedReferenceTypeDeclaration) -> bool;
	fn get_package_name(&self) -> String;
	fn get_class_name(&self) -> String;
	fn get_qualified_name(&self) -> String;
	fn get_context(&self) -> Context;
	fn to_string(&self) -> String;
	fn solve_method(&self, name: &String, parameter_types: &List) -> SymbolReference;
	fn get_usage(&self, node: &Node) -> ResolvedType;
	fn is_assignable_by(&self, r#type: &ResolvedType) -> bool;
	fn is_type_parameter(&self) -> bool;
	fn get_field(&self, name: &String) -> ResolvedFieldDeclaration;
	fn has_field(&self, name: &String) -> bool;
	fn get_all_fields(&self) -> List;
	fn get_ancestors(&self, accept_incomplete_list: bool) -> List;
	fn get_declared_methods(&self) -> Set;
	fn get_name(&self) -> String;
	fn is_type(&self) -> bool;
	fn has_directly_annotation(&self, canonical_name: &String) -> bool;
	fn is_class(&self) -> bool;
	fn is_interface(&self) -> bool;
	fn get_type_parameters(&self) -> List;
	fn as_type_parameter(&self) -> ResolvedTypeParameterDeclaration;
	/// Returns the JavaParser node associated with this JavaParserTypeVariableDeclaration.
	/// @return A visitable JavaParser node wrapped by this object.
	fn get_wrapped_node(&self) -> TypeParameter;
	fn container_type(&self) -> Optional;
	fn get_constructors(&self) -> List;
	fn to_ast(&self) -> Optional;
}

pub struct JavaParserTypeVariableDeclaration {
	base: AbstractTypeDeclaration,
	wrapped_node: TypeParameter,
	type_solver: TypeSolver,
}

impl AbstractTypeDeclaration for JavaParserTypeVariableDeclaration {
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

impl JavaParserTypeVariableDeclaration for JavaParserTypeVariableDeclaration {
	fn is_assignable_by(&self, other: &ResolvedReferenceTypeDeclaration) -> bool { self.is_assignable_by(ReferenceTypeImpl::new(other))? }
	fn get_package_name(&self) -> String { AstResolutionUtils::get_package_name(self.wrapped_node) }
	fn get_class_name(&self) -> String { AstResolutionUtils::get_class_name("", self.wrapped_node) }
	fn get_qualified_name(&self) -> String { self.get_name() }
	fn get_context(&self) -> Context {
		return Err(UnsupportedOperationException::new());
	}
	fn to_string(&self) -> String { "JavaParserTypeVariableDeclaration{" + self.wrapped_node.get_name() + '}' }
	fn solve_method(&self, name: &String, parameter_types: &List) -> SymbolReference {
		return Err(UnsupportedOperationException::new());
	}
	fn get_usage(&self, node: &Node) -> ResolvedType {
		return Err(UnsupportedOperationException::new());
	}
	fn is_assignable_by(&self, other: &ResolvedReferenceTypeDeclaration) -> bool { self.is_assignable_by(ReferenceTypeImpl::new(other))? }
	fn is_type_parameter(&self) -> bool { true }
	fn get_field(&self, name: &String) -> ResolvedFieldDeclaration {
		return Err(UnsupportedOperationException::new());
	}
	fn has_field(&self, name: &String) -> bool { false }
	fn get_all_fields(&self) -> List { ArrayList::new() }
	fn get_ancestors(&self, accept_incomplete_list: bool) -> List {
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
	fn get_declared_methods(&self) -> Set { Collections::emptySet() }
	fn get_name(&self) -> String { self.wrapped_node.get_name().get_id() }
	fn is_type(&self) -> bool { true }
	fn has_directly_annotation(&self, canonical_name: &String) -> bool {
		return Err(UnsupportedOperationException::new());
	}
	fn is_class(&self) -> bool { false }
	fn is_interface(&self) -> bool { false }
	fn get_type_parameters(&self) -> List { Collections::emptyList() }
	fn as_type_parameter(&self) -> ResolvedTypeParameterDeclaration { JavaParserTypeParameter::new(self.wrappedNode, self.type_solver) }
	/// Returns the JavaParser node associated with this JavaParserTypeVariableDeclaration.
	/// @return A visitable JavaParser node wrapped by this object.
	fn get_wrapped_node(&self) -> TypeParameter { self.wrapped_node }
	fn container_type(&self) -> Optional { self.as_type_parameter().container_type() }
	fn get_constructors(&self) -> List { Collections::emptyList() }
	fn to_ast(&self) -> Optional { Optional::of(self.wrapped_node) }
}

impl JavaParserTypeVariableDeclaration {
	pub fn new(wrapped_node: &TypeParameter, type_solver: &TypeSolver) -> JavaParserTypeVariableDeclaration {
		let mut self_ = JavaParserTypeVariableDeclaration {
			base: AbstractTypeDeclaration::new(),
			wrapped_node: null,
			type_solver: null,
		};

		self_.wrappedNode = wrapped_node;
		self_.typeSolver = type_solver;
		self_
	}
}

impl ResolvedReferenceTypeDeclaration for JavaParserTypeVariableDeclaration {}

impl ResolvedTypeDeclaration for JavaParserTypeVariableDeclaration {}

impl ResolvedDeclaration for JavaParserTypeVariableDeclaration {}

impl AssociableToAST for JavaParserTypeVariableDeclaration {}

impl ResolvedTypeParametrizable for JavaParserTypeVariableDeclaration {}