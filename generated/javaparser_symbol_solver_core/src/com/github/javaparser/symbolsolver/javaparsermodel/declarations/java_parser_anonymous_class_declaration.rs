use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::field_declaration::FieldDeclaration;
use javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration;
use javaparser_core::com::github::javaparser::ast::body::type_declaration::TypeDeclaration;
use javaparser_core::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr;
use javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::core::resolution::method_usage_resolution_capability::MethodUsageResolutionCapability;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_factory::JavaParserFactory;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::object_creation_context::ObjectCreationContext;
use crate::com::github::javaparser::symbolsolver::logic::abstract_class_declaration::AbstractClassDeclaration;
// use com::google::common::collect::ImmutableList;  // no such package in this run
// use com::google::common::collect::Lists;  // no such package in this run
use java::util;
use java::util::stream::Collectors;

/// An anonymous class declaration representation.
pub trait JavaParserAnonymousClassDeclaration: crate::com::github::javaparser::symbolsolver::logic::abstract_class_declaration::AbstractClassDeclaration {
	fn get_super_type_declaration(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration;
	fn find_members_of_kind<T>(&self, member_class: &java::lang::Class) -> java::util::List;
	fn get_context(&self) -> javaparser_core::com::github::javaparser::resolution::context::Context;
	fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn solve_method_as_usage(&self, name: &java::lang::String, argument_types: &java::util::List, invocation_context: &javaparser_core::com::github::javaparser::resolution::context::Context, type_parameters: &java::util::List) -> java::util::Optional;
	fn get_super_class(&self) -> java::util::Optional;
	fn get_interfaces(&self) -> java::util::List;
	fn get_constructors(&self) -> java::util::List;
	fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
	fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List;
	fn get_all_fields(&self) -> java::util::List;
	fn get_declared_methods(&self) -> java::util::Set;
	fn is_assignable_by(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool;
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool;
	fn has_directly_annotation(&self, qualified_name: &java::lang::String) -> bool;
	fn get_package_name(&self) -> java::lang::String;
	fn get_class_name(&self) -> java::lang::String;
	fn get_qualified_name(&self) -> java::lang::String;
	fn internal_types(&self) -> java::util::Set;
	fn get_name(&self) -> java::lang::String;
	fn get_type_parameters(&self) -> java::util::List;
	fn container_type(&self) -> java::util::Optional;
	fn to_ast(&self) -> java::util::Optional;
}

pub struct JavaParserAnonymousClassDeclaration {
	base: crate::com::github::javaparser::symbolsolver::logic::abstract_class_declaration::AbstractClassDeclaration,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	wrapped_node: javaparser_core::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr,
	super_type_declaration: javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration,
	name: java::lang::String,
}

impl crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration for JavaParserAnonymousClassDeclaration {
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

impl crate::com::github::javaparser::symbolsolver::logic::abstract_class_declaration::AbstractClassDeclaration for JavaParserAnonymousClassDeclaration {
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
	fn object(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType { ReferenceTypeImpl::new(&self.type_solver.get_solved_java_lang_object()?) }
}

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_anonymous_class_declaration::JavaParserAnonymousClassDeclaration for JavaParserAnonymousClassDeclaration {
	fn get_super_type_declaration(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration { self.super_type_declaration }
	fn find_members_of_kind<T>(&self, member_class: &java::lang::Class) -> java::util::List {
		if self.wrapped_node.get_anonymous_class_body().isPresent() {
			return self.wrapped_node.get_anonymous_class_body().get().stream().filter(|node| member_class.isAssignableFrom(&node.getClass())).map(memberClass::cast).collect(&Collectors::toList());
		}
		return Collections::emptyList();
	}
	fn get_context(&self) -> javaparser_core::com::github::javaparser::resolution::context::Context { JavaParserFactory::get_context(self.wrapped_node, self.type_solver)? }
	fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference { self.get_context()?.solve_method(name, arguments_types, static_only) }
	fn solve_method_as_usage(&self, name: &java::lang::String, argument_types: &java::util::List, invocation_context: &javaparser_core::com::github::javaparser::resolution::context::Context, type_parameters: &java::util::List) -> java::util::Optional { self.get_context()?.solve_method_as_usage(name, argument_types) }
	fn get_super_class(&self) -> java::util::Optional {
		let super_r_r_t_d: ResolvedReferenceTypeDeclaration = self.super_type_declaration.as_reference_type()?;
		if super_r_r_t_d == null {
			return Optional::empty();
		}
		return Optional::of(ReferenceTypeImpl::new(super_r_r_t_d));
	}
	fn get_interfaces(&self) -> java::util::List { self.super_type_declaration.as_reference_type()?.get_ancestors().stream().filter(|r#type| r#type.get_type_declaration().isPresent()).filter(|r#type| r#type.get_type_declaration().get().is_interface()).collect(&Collectors::toList()) }
	fn get_constructors(&self) -> java::util::List {
		if self.super_type_declaration.is_interface() {
			return Collections::singletonList(DefaultConstructorDeclaration::new(self));
		}
		return self.super_type_declaration.as_reference_type()?.get_constructors();
	}
	fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier { javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier::Private }
	fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List {
		let builder: ImmutableList.Builder<ResolvedReferenceType> = ImmutableList.builder();
		// Only add the super type if it is present (e.g. java.lang.Object has no super class)
		self.get_super_class()?.ifPresent(builder::add);
		// All all ancestors of the super type..?
		builder.add_all(&self.super_type_declaration.as_reference_type()?.get_ancestors(accept_incomplete_list));
		return builder.build();
	}
	fn get_all_fields(&self) -> java::util::List {
		let my_fields: List = self.find_members_of_kind(java::lang::class_of::<FieldDeclaration>()).stream().flatMap(|field| field.get_variables().stream().map(|variable| JavaParserFieldDeclaration::new(variable, self.type_solver))).collect(&Collectors::toList());
		// TODO: Figure out if it is appropriate to remove the orElseThrow() -- if so, how...
		let super_class_fields: List = self.get_super_class()?.orElseThrow(|| RuntimeException::new("super class unexpectedly empty")).get_type_declaration().orElseThrow(|| RuntimeException::new("TypeDeclaration unexpectedly empty.")).get_all_fields();
		// TODO: Figure out if it is appropriate to remove the orElseThrow() -- if so, how...
		let interface_fields: List = self.get_interfaces()?.stream().flatMap(|interface_reference_type| interface_reference_type.get_type_declaration().orElseThrow(|| RuntimeException::new("TypeDeclaration unexpectedly empty.")).get_all_fields().stream()).collect(&Collectors::toList());
		return ImmutableList<ResolvedFieldDeclaration>.builder().add_all(my_fields).add_all(super_class_fields).add_all(interface_fields).build();
	}
	fn get_declared_methods(&self) -> java::util::Set { self.find_members_of_kind(java::lang::class_of::<MethodDeclaration>()).stream().map(|method| JavaParserMethodDeclaration::new(method, self.type_solver)).collect(&Collectors::toSet()) }
	fn is_assignable_by(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool { false }
	fn is_assignable_by(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool { false }
	fn has_directly_annotation(&self, qualified_name: &java::lang::String) -> bool { false }
	fn get_package_name(&self) -> java::lang::String { AstResolutionUtils::get_package_name(self.wrapped_node) }
	fn get_class_name(&self) -> java::lang::String { AstResolutionUtils::get_class_name("", self.wrapped_node) }
	fn get_qualified_name(&self) -> java::lang::String {
		let container_name: String = AstResolutionUtils::container_name(&self.wrapped_node.get_parent_node().orElse(null));
		if container_name.isEmpty() {
			return self.get_name();
		}
		return container_name + "." + self.get_name();
	}
	fn internal_types(&self) -> java::util::Set { self.find_members_of_kind(java::lang::class_of::<TypeDeclaration>()).stream().map(|type_member| JavaParserFacade::get(self.type_solver).get_type_declaration(type_member)).collect(&Collectors::toSet()) }
	fn get_name(&self) -> java::lang::String { self.name }
	fn get_type_parameters(&self) -> java::util::List { Lists.new_array_list() }
	fn container_type(&self) -> java::util::Optional {
		return Err(UnsupportedOperationException::new("containerType is not supported for " + self.getClass().getCanonicalName()));
	}
	fn to_ast(&self) -> java::util::Optional { Optional::of(self.wrapped_node) }
}

impl JavaParserAnonymousClassDeclaration {
	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_anonymous_class_declaration::JavaParserAnonymousClassDeclaration {
		let mut self_ = JavaParserAnonymousClassDeclaration {
			base: crate::com::github::javaparser::symbolsolver::logic::abstract_class_declaration::AbstractClassDeclaration::new(),
			type_solver: null,
			wrapped_node: null,
			super_type_declaration: null,
			name: "Anonymous-" + UUID::randomUUID(),
		};

		self_.typeSolver = type_solver;
		self_.wrappedNode = wrapped_node;
		let super_type: ClassOrInterfaceType = wrapped_node.get_type();
		let mut super_type_name: String = super_type.get_name().get_id();
		if super_type.get_scope().isPresent() {
			super_type_name = super_type.get_scope().get().as_string() + "." + super_type_name;
		}
		let context: Context = ObjectCreationContext::new(wrapped_node, type_solver);
		self_.super_type_declaration = context.solve_type(super_type_name).get_corresponding_declaration();
		self_
	}
}

impl crate::com::github::javaparser::symbolsolver::core::resolution::method_usage_resolution_capability::MethodUsageResolutionCapability for JavaParserAnonymousClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration for JavaParserAnonymousClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for JavaParserAnonymousClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavaParserAnonymousClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavaParserAnonymousClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for JavaParserAnonymousClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration for JavaParserAnonymousClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier for JavaParserAnonymousClassDeclaration {}

impl crate::com::github::javaparser::resolution::logic::method_resolution_capability::MethodResolutionCapability for JavaParserAnonymousClassDeclaration {}