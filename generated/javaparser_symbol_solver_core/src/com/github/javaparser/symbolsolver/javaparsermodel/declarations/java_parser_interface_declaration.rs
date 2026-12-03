use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
use javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use javaparser_core::com::github::javaparser::resolution::declarations;
use javaparser_core::com::github::javaparser::resolution::logic::method_resolution_capability::MethodResolutionCapability;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::lazy_type::LazyType;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::core::resolution::method_usage_resolution_capability::MethodUsageResolutionCapability;
use crate::com::github::javaparser::symbolsolver::core::resolution::symbol_resolution_capability::SymbolResolutionCapability;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_factory::JavaParserFactory;
use crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration;
use crate::com::github::javaparser::symbolsolver::resolution::symbol_solver::SymbolSolver;
use java::util;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
pub trait JavaParserInterfaceDeclaration: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration {
	fn get_declared_methods(&self) -> java::util::Set;
	fn get_context(&self) -> javaparser_core::com::github::javaparser::resolution::context::Context;
	fn get_usage(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
	fn equals(&self, o: &java::lang::Object) -> bool;
	fn hash_code(&self) -> i32;
	fn get_name(&self) -> java::lang::String;
	fn as_interface(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_interface_declaration::ResolvedInterfaceDeclaration;
	fn has_directly_annotation(&self, canonical_name: &java::lang::String) -> bool;
	/*
	     * Returns a set of the declared annotation on this type
	     */
	fn get_declared_annotations(&self) -> java::util::Set;
	fn is_interface(&self) -> bool;
	fn get_interfaces_extended(&self) -> java::util::List;
	fn get_package_name(&self) -> java::lang::String;
	fn get_class_name(&self) -> java::lang::String;
	fn get_qualified_name(&self) -> java::lang::String;
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool;
	fn is_assignable_by(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool;
	fn can_be_assigned_to(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool;
	fn is_type_parameter(&self) -> bool;
	fn get_all_fields(&self) -> java::util::List;
	fn to_string(&self) -> java::lang::String;
	/// This method is deprecated because it receives the TypesSolver as a parameter.
	/// Eventually we would like to remove all usages of TypeSolver as a parameter.
	/// Also, resolution should move out of declarations, so that they are pure declarations and the resolution should
	/// work for JavaParser, Reflection and Javassist classes in the same way and not be specific to the three
	/// implementations.
	fn solve_type(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn solve_method_as_usage(&self, name: &java::lang::String, argument_types: &java::util::List, invocation_context: &javaparser_core::com::github::javaparser::resolution::context::Context, type_parameters: &java::util::List) -> java::util::Optional;
	fn solve_symbol(&self, name: &java::lang::String, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List;
	fn get_type_parameters(&self) -> java::util::List;
	/// Returns the JavaParser node associated with this JavaParserInterfaceDeclaration.
	/// @return A visitable JavaParser node wrapped by this object.
	fn get_wrapped_node(&self) -> javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
	fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
	fn internal_types(&self) -> java::util::Set;
	fn container_type(&self) -> java::util::Optional;
	fn get_constructors(&self) -> java::util::List;
	fn to_ast(&self) -> java::util::Optional;
	/// ///
	/// /// Private methods
	/// ///
	fn to_reference_type(&self, class_or_interface_type: &javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType) -> javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
}

pub struct JavaParserInterfaceDeclaration {
	base: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	wrapped_node: javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration,
	java_parser_type_adapter: crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_type_adapter::JavaParserTypeAdapter,
}

impl crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration for JavaParserInterfaceDeclaration {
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

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_interface_declaration::JavaParserInterfaceDeclaration for JavaParserInterfaceDeclaration {
	fn get_declared_methods(&self) -> java::util::Set { self.java_parser_type_adapter.get_declared_methods() }
	fn get_context(&self) -> javaparser_core::com::github::javaparser::resolution::context::Context { JavaParserFactory::get_context(self.wrapped_node, self.type_solver)? }
	fn get_usage(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new());
	}
	fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: JavaParserInterfaceDeclaration = o as JavaParserInterfaceDeclaration;
		return self.wrapped_node.equals(that.wrappedNode);
	}
	fn hash_code(&self) -> i32 { self.wrapped_node.hash_code() }
	fn get_name(&self) -> java::lang::String { self.wrapped_node.get_name().get_id() }
	fn as_interface(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_interface_declaration::ResolvedInterfaceDeclaration { self }
	fn has_directly_annotation(&self, canonical_name: &java::lang::String) -> bool { AstResolutionUtils::has_directly_annotation(self.wrapped_node, self.type_solver, canonical_name)? }
	/*
	     * Returns a set of the declared annotation on this type
	     */
	fn get_declared_annotations(&self) -> java::util::Set { self.java_parser_type_adapter.get_declared_annotations() }
	fn is_interface(&self) -> bool { true }
	fn get_interfaces_extended(&self) -> java::util::List {
		let interfaces: List = ArrayList::new();
		for t in self.wrapped_node.get_extended_types() {
			interfaces.add(&self.to_reference_type(t)?);
		}
		return interfaces;
	}
	fn get_package_name(&self) -> java::lang::String { self.java_parser_type_adapter.get_package_name() }
	fn get_class_name(&self) -> java::lang::String { self.java_parser_type_adapter.get_class_name() }
	fn get_qualified_name(&self) -> java::lang::String { self.java_parser_type_adapter.get_qualified_name() }
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool { self.java_parser_type_adapter.is_assignable_by(other) }
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool { self.java_parser_type_adapter.is_assignable_by(other) }
	fn can_be_assigned_to(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool {
		// TODO consider generic types
		if self.get_qualified_name().equals(&other.get_qualified_name()) {
			return true;
		}
		if self.wrappedNode.get_extended_types() != null {
			for r#type in self.wrapped_node.get_extended_types() {
				let ancestor: ResolvedReferenceTypeDeclaration = SymbolSolver::new(self.type_solver).solve_type(r#type)? as ResolvedReferenceTypeDeclaration;
				if ancestor.can_be_assigned_to(other) {
					return true;
				}
			}
		}
		// TODO FIXME: Remove null check -- should be an empty list...
		if self.wrappedNode.get_implemented_types() != null {
			for r#type in self.wrapped_node.get_implemented_types() {
				let ancestor: ResolvedReferenceTypeDeclaration = SymbolSolver::new(self.type_solver).solve_type(r#type)? as ResolvedReferenceTypeDeclaration;
				if ancestor.can_be_assigned_to(other) {
					return true;
				}
			}
		}
		return false;
	}
	fn is_type_parameter(&self) -> bool { false }
	fn get_all_fields(&self) -> java::util::List {
		let fields: List = self.java_parser_type_adapter.get_fields_for_declared_variables();
		self.get_ancestors().stream().filter(|ancestor| ancestor.get_type_declaration().isPresent()).forEach(|ancestor| ancestor.get_type_declaration().get().get_all_fields().for_each(|f| {
			fields.add(Anon::new());
		}));
		return fields;
	}
	fn to_string(&self) -> java::lang::String { "JavaParserInterfaceDeclaration{" + "wrappedNode=" + self.wrapped_node + '}' }
	/// This method is deprecated because it receives the TypesSolver as a parameter.
	/// Eventually we would like to remove all usages of TypeSolver as a parameter.
	/// Also, resolution should move out of declarations, so that they are pure declarations and the resolution should
	/// work for JavaParser, Reflection and Javassist classes in the same way and not be specific to the three
	/// implementations.
	fn solve_type(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		if self.wrappedNode.get_name().get_id().equals(name) {
			return SymbolReference::solved(self);
		}
		let r#ref: SymbolReference<ResolvedTypeDeclaration> = self.java_parser_type_adapter.solve_type(name)?;
		if r#ref.is_solved() {
			return r#ref;
		}
		let prefix: String = self.wrapped_node.get_name().as_string() + ".";
		if name.startsWith(prefix) && name.length() > prefix.length() {
			return JavaParserInterfaceDeclaration::new(self.wrappedNode, self.type_solver).solve_type(&name.substring(&prefix.length()))?;
		}
		return self.get_context()?.get_parent().orElseThrow(|| RuntimeException::new("Parent context unexpectedly empty.")).solve_type(name);
	}
	fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference { self.get_context()?.solve_method(name, arguments_types, static_only) }
	fn solve_method_as_usage(&self, name: &java::lang::String, argument_types: &java::util::List, invocation_context: &javaparser_core::com::github::javaparser::resolution::context::Context, type_parameters: &java::util::List) -> java::util::Optional { self.get_context()?.solve_method_as_usage(name, argument_types) }
	fn solve_symbol(&self, name: &java::lang::String, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference { self.get_context()?.solve_symbol(name) }
	fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List {
		let ancestors: List = ArrayList::new();
		if self.wrapped_node.get_extended_types() != null {
			for extended in self.wrapped_node.get_extended_types() {
				let r0 = 'try0: {
					ancestors.add(&match self.to_reference_type(extended) {
						Err(e) => break 'try0 Err(e),
						Ok(s) => s,
					});
					break 'try0 Ok(());
				};
				match r0 {
					Err(e) if java::lang::instance_of::<UnsolvedSymbolException>(e) => {
						if !accept_incomplete_list {
							// gracefully
							break 'try0 Err(e);
						}
					},
					Err(_) => (),
					Ok(_) => (),
				}
			}
		}
		// TODO FIXME: Remove null check -- should be an empty list...
		if self.wrapped_node.get_implemented_types() != null {
			for implemented in self.wrapped_node.get_implemented_types() {
				let r0 = 'try0: {
					ancestors.add(&match self.to_reference_type(implemented) {
						Err(e) => break 'try0 Err(e),
						Ok(s) => s,
					});
					break 'try0 Ok(());
				};
				match r0 {
					Err(e) if java::lang::instance_of::<UnsolvedSymbolException>(e) => {
						if !accept_incomplete_list {
							// gracefully
							break 'try0 Err(e);
						}
					},
					Err(_) => (),
					Ok(_) => (),
				}
			}
		}
		return ancestors;
	}
	fn get_type_parameters(&self) -> java::util::List {
		if self.wrappedNode.get_type_parameters() == null {
			return Collections::emptyList();
		}
		return self.wrappedNode.get_type_parameters().stream().map(|tp| JavaParserTypeParameter::new(tp, self.type_solver)).collect(&Collectors::toList());
	}
	/// Returns the JavaParser node associated with this JavaParserInterfaceDeclaration.
	/// @return A visitable JavaParser node wrapped by this object.
	fn get_wrapped_node(&self) -> javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration { self.wrapped_node }
	fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier { self.wrapped_node.get_access_specifier() }
	fn internal_types(&self) -> java::util::Set { self.java_parser_type_adapter.internal_types() }
	fn container_type(&self) -> java::util::Optional { self.java_parser_type_adapter.container_type() }
	fn get_constructors(&self) -> java::util::List { Collections::emptyList() }
	fn to_ast(&self) -> java::util::Optional { Optional::of(self.wrapped_node) }
	/// ///
	/// /// Private methods
	/// ///
	fn to_reference_type(&self, class_or_interface_type: &javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType) -> javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType {
		let mut r#ref: SymbolReference<? extends ResolvedTypeDeclaration> = null;
		let mut type_name: String = class_or_interface_type.get_name().get_id();
		if class_or_interface_type.get_scope().isPresent() {
			type_name = class_or_interface_type.get_scope().get().as_string() + "." + type_name;
		}
		if type_name.indexOf('.') > -1 {
			r#ref = self.type_solver.try_to_solve_type(type_name);
		}
		if r#ref == null || !r#ref.is_solved() {
			r#ref = self.solve_type(type_name)?;
		}
		if !r#ref.is_solved() {
			return Err(UnsolvedSymbolException::new(&class_or_interface_type.get_name().get_id()));
		}
		if !class_or_interface_type.get_type_arguments().isPresent() {
			return ReferenceTypeImpl::new(&r#ref.get_corresponding_declaration().as_reference_type()?);
		}
		let super_class_type_parameters: List = class_or_interface_type.get_type_arguments().get().stream().map(|ta| LazyType::new(|v| JavaParserFacade::get(self.type_solver).convert(ta, ta))).collect(&Collectors::toList());
		return ReferenceTypeImpl::new(&r#ref.get_corresponding_declaration().as_reference_type()?, super_class_type_parameters);
	}
}

impl JavaParserInterfaceDeclaration {
	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) /* thrown(java.lang.IllegalArgumentException) */ -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_interface_declaration::JavaParserInterfaceDeclaration {
		let mut self_ = JavaParserInterfaceDeclaration {
			base: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration::new(),
			type_solver: null,
			wrapped_node: null,
			java_parser_type_adapter: null,
		};

		if !wrapped_node.is_interface() {
			return Err(IllegalArgumentException::new());
		}
		self_.wrappedNode = wrapped_node;
		self_.typeSolver = type_solver;
		self_.javaParserTypeAdapter = JavaParserTypeAdapter::new(wrapped_node, type_solver);
		self_
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_interface_declaration::ResolvedInterfaceDeclaration for JavaParserInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration for JavaParserInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for JavaParserInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavaParserInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavaParserInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for JavaParserInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for JavaParserInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier for JavaParserInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::logic::method_resolution_capability::MethodResolutionCapability for JavaParserInterfaceDeclaration {}

impl crate::com::github::javaparser::symbolsolver::core::resolution::method_usage_resolution_capability::MethodUsageResolutionCapability for JavaParserInterfaceDeclaration {}

impl crate::com::github::javaparser::symbolsolver::core::resolution::symbol_resolution_capability::SymbolResolutionCapability for JavaParserInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration for JavaParserInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for JavaParserInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavaParserInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavaParserInterfaceDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for JavaParserInterfaceDeclaration {}

struct Anon;

impl Anon {
	pub fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier {
		return f.access_specifier();
	}

	pub fn get_name(&self) -> java::lang::String {
		return f.get_name();
	}

	pub fn get_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return ancestor.use_this_type_parameters_on_the_given_type(&f.get_type());
	}

	pub fn is_static(&self) -> bool {
		return f.is_static();
	}

	pub fn is_volatile(&self) -> bool {
		return f.is_volatile();
	}

	pub fn declaring_type(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration {
		return f.declaring_type();
	}

	pub fn to_ast(&self) -> java::util::Optional {
		return f.to_ast();
	}
}