use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
use javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use javaparser_core::com::github::javaparser::resolution::declarations;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::lazy_type::LazyType;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::core::resolution::method_usage_resolution_capability::MethodUsageResolutionCapability;
use crate::com::github::javaparser::symbolsolver::core::resolution::symbol_resolution_capability::SymbolResolutionCapability;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_factory::JavaParserFactory;
use crate::com::github::javaparser::symbolsolver::logic::abstract_class_declaration::AbstractClassDeclaration;
use crate::com::github::javaparser::symbolsolver::resolution::symbol_solver::SymbolSolver;
use java::util;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
pub trait JavaParserClassDeclaration: crate::com::github::javaparser::symbolsolver::logic::abstract_class_declaration::AbstractClassDeclaration {
	/// ///
	/// /// Fields
	/// ///
	/// ///
	/// /// Constructors
	/// ///
	/// ///
	/// /// Public methods: from Object
	/// ///
	fn equals(&self, o: &java::lang::Object) -> bool;
	fn hash_code(&self) -> i32;
	fn to_string(&self) -> java::lang::String;
	/// ///
	/// /// Public methods: fields
	/// ///
	fn get_all_fields(&self) -> java::util::List;
	/// ///
	/// /// Public methods
	/// ///
	fn solve_method(&self, name: &java::lang::String, parameter_types: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn solve_method_as_usage(&self, name: &java::lang::String, argument_types: &java::util::List, invocation_context: &javaparser_core::com::github::javaparser::resolution::context::Context, type_parameters: &java::util::List) -> java::util::Optional;
	/// This method is deprecated because the context is an implementation detail that should not be exposed.
	/// Ideally this method should become private. For this reason all further usages of this method are discouraged.
	fn get_context(&self) -> javaparser_core::com::github::javaparser::resolution::context::Context;
	fn get_usage(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
	fn get_name(&self) -> java::lang::String;
	fn get_super_class(&self) -> java::util::Optional;
	fn get_interfaces(&self) -> java::util::List;
	fn get_constructors(&self) -> java::util::List;
	fn has_directly_annotation(&self, canonical_name: &java::lang::String) -> bool;
	/*
	     * Returns a set of the declared annotation on this type
	     */
	fn get_declared_annotations(&self) -> java::util::Set;
	fn is_interface(&self) -> bool;
	fn get_package_name(&self) -> java::lang::String;
	fn get_class_name(&self) -> java::lang::String;
	fn get_qualified_name(&self) -> java::lang::String;
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool;
	fn is_assignable_by(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool;
	fn can_be_assigned_to(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool;
	fn is_type_parameter(&self) -> bool;
	/// Resolution should move out of declarations, so that they are pure declarations and the resolution should
	/// work for JavaParser, Reflection and Javassist classes in the same way and not be specific to the three
	/// implementations.
	fn solve_type(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn solve_symbol(&self, name: &java::lang::String, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List;
	fn is_ancestor(&self, candidate_ancestor: &javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType, own_qualified_name: &java::lang::String) -> bool;
	fn get_declared_methods(&self) -> java::util::Set;
	fn get_type_parameters(&self) -> java::util::List;
	/// Returns the JavaParser node associated with this JavaParserClassDeclaration.
	/// @return A visitable JavaParser node wrapped by this object.
	fn get_wrapped_node(&self) -> javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
	fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
	fn to_ast(&self) -> java::util::Optional;
	fn internal_types(&self) -> java::util::Set;
	fn container_type(&self) -> java::util::Optional;
	/// ///
	/// /// Private methods
	/// ///
	fn to_reference_type(&self, class_or_interface_type: &javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType) -> javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
}

pub struct JavaParserClassDeclaration {
	base: crate::com::github::javaparser::symbolsolver::logic::abstract_class_declaration::AbstractClassDeclaration,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	wrapped_node: javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration,
	java_parser_type_adapter: crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_type_adapter::JavaParserTypeAdapter,
}

impl crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration for JavaParserClassDeclaration {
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

impl crate::com::github::javaparser::symbolsolver::logic::abstract_class_declaration::AbstractClassDeclaration for JavaParserClassDeclaration {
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
	/// /// Protected methods
	/// ///
	fn object(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType {
		let solved_java_lang_object: ResolvedReferenceTypeDeclaration = self.type_solver.get_solved_java_lang_object()?;
		return ReferenceTypeImpl::new(solved_java_lang_object);
	}
}

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_class_declaration::JavaParserClassDeclaration for JavaParserClassDeclaration {
	/// ///
	/// /// Fields
	/// ///
	/// ///
	/// /// Constructors
	/// ///
	/// ///
	/// /// Public methods: from Object
	/// ///
	fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: JavaParserClassDeclaration = o as JavaParserClassDeclaration;
		return self.wrapped_node.equals(that.wrappedNode);
	}
	fn hash_code(&self) -> i32 { self.wrapped_node.hash_code() }
	fn to_string(&self) -> java::lang::String { "JavaParserClassDeclaration{" + "wrappedNode=" + self.wrapped_node + '}' }
	/// ///
	/// /// Public methods: fields
	/// ///
	fn get_all_fields(&self) -> java::util::List {
		let fields: List = self.java_parser_type_adapter.get_fields_for_declared_variables();
		self.get_ancestors(true)?.stream().filter(|ancestor| ancestor.get_type_declaration().isPresent()).forEach(|ancestor| ancestor.get_type_declaration().get().get_all_fields().for_each(|f| {
			fields.add(Anon::new());
		}));
		return fields;
	}
	/// ///
	/// /// Public methods
	/// ///
	fn solve_method(&self, name: &java::lang::String, parameter_types: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let ctx: Context = self.get_context();
		return ctx.solve_method(name, parameter_types, false);
	}
	fn solve_method_as_usage(&self, name: &java::lang::String, argument_types: &java::util::List, invocation_context: &javaparser_core::com::github::javaparser::resolution::context::Context, type_parameters: &java::util::List) -> java::util::Optional { self.get_context().solve_method_as_usage(name, argument_types) }
	/// This method is deprecated because the context is an implementation detail that should not be exposed.
	/// Ideally this method should become private. For this reason all further usages of this method are discouraged.
	fn get_context(&self) -> javaparser_core::com::github::javaparser::resolution::context::Context { JavaParserFactory::get_context(self.wrapped_node, self.type_solver)? }
	fn get_usage(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new());
	}
	fn get_name(&self) -> java::lang::String { self.wrapped_node.get_name().get_id() }
	fn get_super_class(&self) -> java::util::Optional {
		if self.is_java_lang_object() {
			// If this is java.lang.Object, it has no super class.
			return Optional::empty();
		}
		if self.wrapped_node.get_extended_types().is_empty() {
			// All objects implicitly extend java.lang.Object -- inject it here (only when this isn't java.lang.Object)
			return Optional::of(&self.object());
		}
		return Optional::of(&self.to_reference_type(&self.wrapped_node.get_extended_types().get_first().get())?);
	}
	fn get_interfaces(&self) -> java::util::List {
		let interfaces: List = ArrayList::new();
		// TODO FIXME: Remove null check -- should be an empty list...
		if self.wrapped_node.get_implemented_types() != null {
			for t in self.wrapped_node.get_implemented_types() {
				interfaces.add(&self.to_reference_type(t)?);
			}
		}
		return interfaces;
	}
	fn get_constructors(&self) -> java::util::List { AstResolutionUtils::get_constructors(self.wrappedNode, self.type_solver, self) }
	fn has_directly_annotation(&self, canonical_name: &java::lang::String) -> bool { AstResolutionUtils::has_directly_annotation(self.wrapped_node, self.type_solver, canonical_name)? }
	/*
	     * Returns a set of the declared annotation on this type
	     */
	fn get_declared_annotations(&self) -> java::util::Set { self.java_parser_type_adapter.get_declared_annotations() }
	fn is_interface(&self) -> bool { self.wrapped_node.is_interface() }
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
		let optional_super_class: Optional = self.get_super_class()?;
		if optional_super_class.isPresent() {
			let optional_superclass_type_declaration: Optional = optional_super_class.get().get_type_declaration();
			if optional_superclass_type_declaration.isPresent() {
				let superclass_type_declaration: ResolvedReferenceTypeDeclaration = optional_superclass_type_declaration.get();
				if superclass_type_declaration != self && superclass_type_declaration.is_class() {
					if superclass_type_declaration.as_class()?.can_be_assigned_to(other) {
						return true;
					}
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
	/// Resolution should move out of declarations, so that they are pure declarations and the resolution should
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
			return JavaParserClassDeclaration::new(self.wrappedNode, self.type_solver).solve_type(&name.substring(&prefix.length()))?;
		}
		return self.get_context()?.get_parent().orElseThrow(|| RuntimeException::new("Parent context unexpectedly empty.")).solve_type(name);
	}
	/// ///
	/// /// Public methods
	/// ///
	fn solve_method(&self, name: &java::lang::String, parameter_types: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let ctx: Context = self.get_context();
		return ctx.solve_method(name, parameter_types, false);
	}
	fn solve_symbol(&self, name: &java::lang::String, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference { self.get_context()?.solve_symbol(name) }
	fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List {
		let ancestors: List = ArrayList::new();
		// We want to avoid infinite recursion in case of Object having Object as ancestor
		if self.is_java_lang_object() {
			return ancestors;
		}
		let qualified_name: Optional = self.wrapped_node.get_fully_qualified_name();
		if !qualified_name.isPresent() {
			return ancestors;
		}
		let r0 = 'try0: {
			// If a superclass is found, add it as an ancestor
			let super_class: Optional = match self.get_super_class() {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			};
			if super_class.isPresent() {
				if self.is_ancestor(&super_class.get(), &qualified_name.get()) {
					ancestors.add(&super_class.get());
				}
			}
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
		for implemented in self.wrapped_node.get_implemented_types() {
			let r0 = 'try0: {
				// If an implemented interface is found, add it as an ancestor
				let rrt: ResolvedReferenceType = match self.to_reference_type(implemented) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
				if self.is_ancestor(rrt, &qualified_name.get()) {
					ancestors.add(rrt);
				}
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
	fn is_ancestor(&self, candidate_ancestor: &javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType, own_qualified_name: &java::lang::String) -> bool {
		let resolved_reference_type_declaration: Optional = candidate_ancestor.get_type_declaration();
		if resolved_reference_type_declaration.isPresent() {
			let rtd: ResolvedTypeDeclaration = resolved_reference_type_declaration.get().as_type();
			// do not consider an inner or nested class as an ancestor
			return !rtd.has_internal_type(own_qualified_name)?;
		}
		return false;
	}
	fn get_declared_methods(&self) -> java::util::Set { self.java_parser_type_adapter.get_declared_methods() }
	fn get_type_parameters(&self) -> java::util::List { self.wrappedNode.get_type_parameters().stream().map(|tp| JavaParserTypeParameter::new(tp, self.type_solver)).collect(&Collectors::toList()) }
	/// Returns the JavaParser node associated with this JavaParserClassDeclaration.
	/// @return A visitable JavaParser node wrapped by this object.
	fn get_wrapped_node(&self) -> javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration { self.wrapped_node }
	fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier { self.wrapped_node.get_access_specifier() }
	fn to_ast(&self) -> java::util::Optional { Optional::of(self.wrapped_node) }
	fn internal_types(&self) -> java::util::Set { self.java_parser_type_adapter.internal_types() }
	fn container_type(&self) -> java::util::Optional { self.java_parser_type_adapter.container_type() }
	/// ///
	/// /// Private methods
	/// ///
	fn to_reference_type(&self, class_or_interface_type: &javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType) -> javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType {
		let mut class_name: String = class_or_interface_type.get_name().get_id();
		if class_or_interface_type.get_scope().isPresent() {
			// look for the qualified name (for example class of type Rectangle2D.Double)
			class_name = class_or_interface_type.get_scope().get().to_string()? + "." + class_name;
		}
		// Since this is used to resolve reference to "extended" and "implemented" types, and since these type
		// references
		// should not be resolved against member types of the current type, we resolve based on the context containing
		// the class declaration.
		let mut r#ref: SymbolReference<ResolvedTypeDeclaration> = self.get_context()?.get_parent().orElseThrow(|| RuntimeException::new("Parent context unexpectedly empty.")).solve_type(class_name);
		// If unable to solve by the class name alone, attempt to qualify it.
		if !r#ref.is_solved() {
			let local_scope: Optional = class_or_interface_type.get_scope();
			if local_scope.isPresent() {
				let local_name: String = local_scope.get().get_name().get_id() + "." + class_or_interface_type.get_name().get_id();
				r#ref = self.get_context()?.get_parent().orElseThrow(|| RuntimeException::new("Parent context unexpectedly empty.")).solve_type(local_name);
			}
		}
		// If still unable to resolve, throw an exception.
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

impl JavaParserClassDeclaration {
	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) /* thrown(java.lang.IllegalArgumentException) */ -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_class_declaration::JavaParserClassDeclaration {
		let mut self_ = JavaParserClassDeclaration {
			base: crate::com::github::javaparser::symbolsolver::logic::abstract_class_declaration::AbstractClassDeclaration::new(),
			type_solver: null,
			wrapped_node: null,
			java_parser_type_adapter: null,
		};

		if wrapped_node.is_interface() {
			return Err(IllegalArgumentException::new("Interface given"));
		}
		self_.wrappedNode = wrapped_node;
		self_.typeSolver = type_solver;
		self_.javaParserTypeAdapter = JavaParserTypeAdapter::new(wrapped_node, type_solver);
		self_
	}
}

impl crate::com::github::javaparser::symbolsolver::core::resolution::method_usage_resolution_capability::MethodUsageResolutionCapability for JavaParserClassDeclaration {}

impl crate::com::github::javaparser::symbolsolver::core::resolution::symbol_resolution_capability::SymbolResolutionCapability for JavaParserClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration for JavaParserClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for JavaParserClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavaParserClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavaParserClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for JavaParserClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_class_declaration::ResolvedClassDeclaration for JavaParserClassDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier for JavaParserClassDeclaration {}

impl crate::com::github::javaparser::resolution::logic::method_resolution_capability::MethodResolutionCapability for JavaParserClassDeclaration {}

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