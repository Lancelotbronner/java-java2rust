use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration;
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
use javaparser_core::com::github::javaparser::resolution::types::resolved_array_type::ResolvedArrayType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use javaparser_core::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::ResolvedTypeParametersMap;
use crate::com::github::javaparser::symbolsolver::core::resolution::method_usage_resolution_capability::MethodUsageResolutionCapability;
use crate::com::github::javaparser::symbolsolver::core::resolution::symbol_resolution_capability::SymbolResolutionCapability;
use crate::com::github::javaparser::symbolsolver::core::resolution::type_variable_resolution_capability::TypeVariableResolutionCapability;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_factory::JavaParserFactory;
use crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration;
use crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_factory::ReflectionFactory;
use java::util;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
pub trait JavaParserEnumDeclaration: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration {
	fn to_string(&self) -> java::lang::String;
	fn get_declared_methods(&self) -> java::util::Set;
	fn get_context(&self) -> javaparser_core::com::github::javaparser::resolution::context::Context;
	fn get_name(&self) -> java::lang::String;
	fn is_field(&self) -> bool;
	fn is_parameter(&self) -> bool;
	fn is_type(&self) -> bool;
	fn has_directly_annotation(&self, canonical_name: &java::lang::String) -> bool;
	fn can_be_assigned_to(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool;
	fn is_class(&self) -> bool;
	fn is_interface(&self) -> bool;
	fn get_package_name(&self) -> java::lang::String;
	fn get_class_name(&self) -> java::lang::String;
	fn get_qualified_name(&self) -> java::lang::String;
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool;
	fn is_assignable_by(&self, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool;
	fn is_type_parameter(&self) -> bool;
	fn equals(&self, o: &java::lang::Object) -> bool;
	fn hash_code(&self) -> i32;
	fn solve_method_as_usage(&self, name: &java::lang::String, argument_types: &java::util::List, invokation_context: &javaparser_core::com::github::javaparser::resolution::context::Context, type_parameters: &java::util::List) -> java::util::Optional;
	fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn solve_symbol(&self, name: &java::lang::String, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn get_all_fields(&self) -> java::util::List;
	fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List;
	fn to_reference_type(&self, class_or_interface_type: &javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType) -> javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
	/// This method is deprecated because it receives the TypesSolver as a parameter.
	/// Eventually we would like to remove all usages of TypeSolver as a parameter.
	/// Also, resolution should move out of declarations, so that they are pure declarations and the resolution should
	/// work for JavaParser, Reflection and Javassist classes in the same way and not be specific to the three
	/// implementations.
	fn solve_type(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn get_type_parameters(&self) -> java::util::List;
	/// Returns the JavaParser node associated with this JavaParserEnumDeclaration.
	/// @return A visitable JavaParser node wrapped by this object.
	fn get_wrapped_node(&self) -> javaparser_core::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration;
	fn get_enum_constants(&self) -> java::util::List;
	fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
	fn internal_types(&self) -> java::util::Set;
	fn container_type(&self) -> java::util::Optional;
	fn get_constructors(&self) -> java::util::List;
	fn to_ast(&self) -> java::util::Optional;
}

pub struct JavaParserEnumDeclaration {
	base: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	wrapped_node: javaparser_core::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration,
	java_parser_type_adapter: crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_type_adapter::JavaParserTypeAdapter,
}

impl crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration for JavaParserEnumDeclaration {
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

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_enum_declaration::JavaParserEnumDeclaration for JavaParserEnumDeclaration {
	fn to_string(&self) -> java::lang::String { "JavaParserEnumDeclaration{" + "wrappedNode=" + self.wrapped_node + '}' }
	fn get_declared_methods(&self) -> java::util::Set { self.java_parser_type_adapter.get_declared_methods() }
	fn get_context(&self) -> javaparser_core::com::github::javaparser::resolution::context::Context { JavaParserFactory::get_context(self.wrapped_node, self.type_solver)? }
	fn get_name(&self) -> java::lang::String { self.wrapped_node.get_name().get_id() }
	fn is_field(&self) -> bool { false }
	fn is_parameter(&self) -> bool { false }
	fn is_type(&self) -> bool { true }
	fn has_directly_annotation(&self, canonical_name: &java::lang::String) -> bool { AstResolutionUtils::has_directly_annotation(self.wrapped_node, self.type_solver, canonical_name)? }
	fn can_be_assigned_to(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool {
		let other_name: String = other.get_qualified_name();
		// Enums cannot be extended
		if other_name.equals(&self.get_qualified_name()) {
			return true;
		}
		if JAVA_LANG_ENUM.equals(other_name) {
			return true;
		}
		// Enum implements Comparable and Serializable
		if other_name.equals(JAVA_LANG_COMPARABLE) {
			return true;
		}
		if other_name.equals(JAVA_IO_SERIALIZABLE) {
			return true;
		}
		return other.is_java_lang_object();
	}
	fn is_class(&self) -> bool { false }
	fn is_interface(&self) -> bool { false }
	fn get_package_name(&self) -> java::lang::String { self.java_parser_type_adapter.get_package_name() }
	fn get_class_name(&self) -> java::lang::String { self.java_parser_type_adapter.get_class_name() }
	fn get_qualified_name(&self) -> java::lang::String { self.java_parser_type_adapter.get_qualified_name() }
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool { self.java_parser_type_adapter.is_assignable_by(other) }
	fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> bool { self.java_parser_type_adapter.is_assignable_by(other) }
	fn is_type_parameter(&self) -> bool { false }
	fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: JavaParserEnumDeclaration = o as JavaParserEnumDeclaration;
		return self.wrapped_node.equals(that.wrappedNode);
	}
	fn hash_code(&self) -> i32 { self.wrapped_node.hash_code() }
	fn solve_method_as_usage(&self, name: &java::lang::String, argument_types: &java::util::List, invokation_context: &javaparser_core::com::github::javaparser::resolution::context::Context, type_parameters: &java::util::List) -> java::util::Optional {
		if crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_enum_declaration::JavaParserEnumDeclaration::VALUES.equals(name) && argument_types.isEmpty() {
			return Optional::of(MethodUsage::new(ValuesMethod::new(self, self.type_solver)));
		}
		if crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_enum_declaration::JavaParserEnumDeclaration::VALUE_OF.equals(name) && argument_types.size() == 1 {
			let argument: ResolvedType = argument_types.get(0);
			if argument.is_reference_type() && "java.lang.String".equals(&argument.as_reference_type()?.get_qualified_name()) {
				return Optional::of(MethodUsage::new(ValueOfMethod::new(self, self.type_solver)));
			}
		}
		return self.get_context()?.solve_method_as_usage(name, argument_types);
	}
	fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		if crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_enum_declaration::JavaParserEnumDeclaration::VALUES.equals(name) && arguments_types.isEmpty() {
			return SymbolReference::solved(ValuesMethod::new(self, self.type_solver));
		}
		if crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_enum_declaration::JavaParserEnumDeclaration::VALUE_OF.equals(name) && arguments_types.size() == 1 {
			let argument: ResolvedType = arguments_types.get(0);
			if argument.is_reference_type() && "java.lang.String".equals(&argument.as_reference_type()?.get_qualified_name()) {
				return SymbolReference::solved(ValueOfMethod::new(self, self.type_solver));
			}
		}
		return self.get_context()?.solve_method(name, arguments_types, static_only);
	}
	fn solve_symbol(&self, name: &java::lang::String, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference { self.get_context()?.solve_symbol(name) }
	fn get_all_fields(&self) -> java::util::List {
		let fields: List = self.java_parser_type_adapter.get_fields_for_declared_variables();
		self.get_ancestors().forEach(|a| fields.addAll(&a.get_all_fields_visible_to_inheritors()));
		return fields;
	}
	fn get_ancestors(&self, accept_incomplete_list: bool) -> java::util::List {
		let ancestors: List = ArrayList::new();
		let mut enum_class: ResolvedReferenceType = ReflectionFactory::type_usage_for(java::lang::class_of::<Enum>(), self.type_solver)?.as_reference_type()?;
		if enum_class.get_type_declaration().isPresent() {
			let e_type_parameter: ResolvedTypeParameterDeclaration = enum_class.get_type_declaration().get().get_type_parameters().get(0);
			enum_class = enum_class.derive_type_parameters(&Builder::new().set_value(e_type_parameter, ReferenceTypeImpl::new(self)).build());
			ancestors.add(enum_class);
		} else {// Consider IllegalStateException or similar?
		}
		// TODO FIXME: Remove null check -- should be an empty list...
		if self.wrapped_node.get_implemented_types() != null {
			for implemented_type in self.wrapped_node.get_implemented_types() {
				let r0 = 'try0: {
					ancestors.add(&match self.to_reference_type(implemented_type) {
						Err(e) => break 'try0 Err(e),
						Ok(s) => s,
					});
					break 'try0 Ok(());
				};
				match r0 {
					Err(e) if java::lang::instance_of::<UnsolvedSymbolException>(e) => {
						if !accept_incomplete_list {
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
	fn to_reference_type(&self, class_or_interface_type: &javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType) -> javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType {
		let mut class_name: String = class_or_interface_type.get_name().get_id();
		if class_or_interface_type.get_scope().isPresent() {
			// look for the qualified name (for example class of type Rectangle2D.Double)
			class_name = class_or_interface_type.get_scope().get().to_string()? + "." + class_name;
		}
		let r#ref: SymbolReference<ResolvedTypeDeclaration> = self.solve_type(class_name);
		if !r#ref.is_solved() {
			return Err(UnsolvedSymbolException::new(&class_or_interface_type.get_name().get_id()));
		}
		if !class_or_interface_type.get_type_arguments().isPresent() {
			return ReferenceTypeImpl::new(&r#ref.get_corresponding_declaration().as_reference_type()?);
		}
		let super_class_type_parameters: List = class_or_interface_type.get_type_arguments().get().stream().map(|ta| LazyType::new(|v| JavaParserFacade::get(self.type_solver).convert(ta, ta))).collect(&Collectors::toList());
		return ReferenceTypeImpl::new(&r#ref.get_corresponding_declaration().as_reference_type()?, super_class_type_parameters);
	}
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
		return self.get_context()?.get_parent().orElseThrow(|| RuntimeException::new("Parent context unexpectedly empty.")).solve_type(name);
	}
	fn get_type_parameters(&self) -> java::util::List { Collections::emptyList() }
	/// Returns the JavaParser node associated with this JavaParserEnumDeclaration.
	/// @return A visitable JavaParser node wrapped by this object.
	fn get_wrapped_node(&self) -> javaparser_core::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration { self.wrapped_node }
	fn get_enum_constants(&self) -> java::util::List { self.wrapped_node.get_entries().stream().map(|entry| JavaParserEnumConstantDeclaration::new(entry, self.type_solver)).collect(&Collectors::toList()) }
	fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier { self.wrapped_node.get_access_specifier() }
	fn internal_types(&self) -> java::util::Set { self.java_parser_type_adapter.internal_types() }
	fn container_type(&self) -> java::util::Optional { self.java_parser_type_adapter.container_type() }
	fn get_constructors(&self) -> java::util::List { AstResolutionUtils::get_constructors(self.wrappedNode, self.type_solver, self) }
	fn to_ast(&self) -> java::util::Optional { Optional::of(self.wrapped_node) }
}

impl JavaParserEnumDeclaration {
	const VALUES: java::lang::String = "values";

	const VALUE_OF: java::lang::String = "valueOf";

	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_enum_declaration::JavaParserEnumDeclaration {
		let mut self_ = JavaParserEnumDeclaration {
			base: crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration::new(),
			type_solver: null,
			wrapped_node: null,
			java_parser_type_adapter: null,
		};

		self_.wrappedNode = wrapped_node;
		self_.typeSolver = type_solver;
		self_.javaParserTypeAdapter = JavaParserTypeAdapter::new(wrapped_node, type_solver);
		self_
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_enum_declaration::ResolvedEnumDeclaration for JavaParserEnumDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration for JavaParserEnumDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for JavaParserEnumDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavaParserEnumDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavaParserEnumDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for JavaParserEnumDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier for JavaParserEnumDeclaration {}

impl crate::com::github::javaparser::resolution::logic::method_resolution_capability::MethodResolutionCapability for JavaParserEnumDeclaration {}

impl crate::com::github::javaparser::symbolsolver::core::resolution::method_usage_resolution_capability::MethodUsageResolutionCapability for JavaParserEnumDeclaration {}

impl crate::com::github::javaparser::symbolsolver::core::resolution::symbol_resolution_capability::SymbolResolutionCapability for JavaParserEnumDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration for JavaParserEnumDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration for JavaParserEnumDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavaParserEnumDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavaParserEnumDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for JavaParserEnumDeclaration {}

/// Needed by ContextHelper
/// An implicitly declared method {@code public static E[] values()}, which returns an array containing the
/// enum constants of {@code E}, in the same order as they appear in the body of the declaration of E.
/// @see <a href="https://docs.oracle.com/javase/specs/jls/se7/html/jls-8.html#jls-8.9.2">https://docs.oracle.com/javase/specs/jls/se7/html/jls-8.html#jls-8.9.2</a>
/// @see <a href="https://docs.oracle.com/javase/specs/jls/se8/html/jls-8.html#jls-8.9.3">https://docs.oracle.com/javase/specs/jls/se8/html/jls-8.html#jls-8.9.3</a>
/// @see <a href="https://docs.oracle.com/javase/specs/jls/se8/html/jls-14.html#jls-8.9.3">https://docs.oracle.com/javase/specs/jls/se8/html/jls-14.html#jls-8.9.3</a>
pub struct ValuesMethod {
	enum_declaration: crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_enum_declaration::JavaParserEnumDeclaration,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl ValuesMethod {
	pub fn new(enum_declaration: &crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_enum_declaration::JavaParserEnumDeclaration, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_enum_declaration::ValuesMethod {
		let mut self_ = ValuesMethod {
			enum_declaration: null,
			type_solver: null,
		};

		self_.enumDeclaration = enum_declaration;
		self_.typeSolver = type_solver;
		self_
	}

	pub fn declaring_type(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		return self.enum_declaration;
	}

	pub fn get_return_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return ResolvedArrayType::new(ReferenceTypeImpl::new(self.enum_declaration));
	}

	pub fn get_number_of_params(&self) -> i32 {
		return 0;
	}

	pub fn get_param(&self, i: i32) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration {
		return Err(UnsupportedOperationException::new());
	}

	pub fn get_usage(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage {
		return Err(UnsupportedOperationException::new());
	}

	pub fn resolve_type_variables(&self, context: &javaparser_core::com::github::javaparser::resolution::context::Context, parameter_types: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage {
		return MethodUsage::new(self);
	}

	pub fn is_abstract(&self) -> bool {
		return Err(UnsupportedOperationException::new());
	}

	pub fn is_default_method(&self) -> bool {
		return false;
	}

	pub fn is_static(&self) -> bool {
		return true;
	}

	pub fn get_name(&self) -> java::lang::String {
		return crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_enum_declaration::JavaParserEnumDeclaration::VALUES;
	}

	pub fn get_type_parameters(&self) -> java::util::List {
		return Collections::emptyList();
	}

	pub fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier {
		return self.enum_declaration.get_wrapped_node().get_access_specifier();
	}

	pub fn get_number_of_specified_exceptions(&self) -> i32 {
		return 0;
	}

	pub fn get_specified_exception(&self, index: i32) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new("The values method of an enum does not throw any exception"));
	}

	pub fn to_ast(&self) -> java::util::Optional {
		return self.enum_declaration.to_ast();
	}

	pub fn to_descriptor(&self) -> java::lang::String {
		return String::format("()%s", &self.get_return_type().to_descriptor());
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration for ValuesMethod {}

impl crate::com::github::javaparser::resolution::declarations::resolved_method_like_declaration::ResolvedMethodLikeDeclaration for ValuesMethod {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for ValuesMethod {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for ValuesMethod {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for ValuesMethod {}

impl crate::com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier for ValuesMethod {}

impl crate::com::github::javaparser::symbolsolver::core::resolution::type_variable_resolution_capability::TypeVariableResolutionCapability for ValuesMethod {}

/// Needed by ContextHelper
/// An implicitly declared method {@code public static E valueOf(String name)}, which returns the
/// enum constant of {@code E} with the specified name.
/// @see <a href="https://docs.oracle.com/javase/specs/jls/se7/html/jls-8.html#jls-8.9.2">https://docs.oracle.com/javase/specs/jls/se7/html/jls-8.html#jls-8.9.2</a>
/// @see <a href="https://docs.oracle.com/javase/specs/jls/se8/html/jls-8.html#jls-8.9.3">https://docs.oracle.com/javase/specs/jls/se8/html/jls-8.html#jls-8.9.3</a>
/// @see <a href="https://docs.oracle.com/javase/specs/jls/se8/html/jls-14.html#jls-8.9.3">https://docs.oracle.com/javase/specs/jls/se8/html/jls-14.html#jls-8.9.3</a>
pub struct ValueOfMethod {
	enum_declaration: crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_enum_declaration::JavaParserEnumDeclaration,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl ValueOfMethod {
	pub fn new(enum_declaration: &crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_enum_declaration::JavaParserEnumDeclaration, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_enum_declaration::ValueOfMethod {
		let mut self_ = ValueOfMethod {
			enum_declaration: null,
			type_solver: null,
		};

		self_.enumDeclaration = enum_declaration;
		self_.typeSolver = type_solver;
		self_
	}

	pub fn declaring_type(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		return self.enum_declaration;
	}

	pub fn get_return_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return ReferenceTypeImpl::new(self.enum_declaration);
	}

	pub fn get_number_of_params(&self) -> i32 {
		return 1;
	}

	pub fn get_param(&self, i: i32) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration {
		if i == 0 {
			return || {
				return "name";
			};
		}
		return Err(IllegalArgumentException::new("Invalid parameter index!"));
	}

	pub fn get_usage(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage {
		return Err(UnsupportedOperationException::new());
	}

	pub fn resolve_type_variables(&self, context: &javaparser_core::com::github::javaparser::resolution::context::Context, parameter_types: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage {
		return MethodUsage::new(self);
	}

	pub fn is_abstract(&self) -> bool {
		return false;
	}

	pub fn is_default_method(&self) -> bool {
		return false;
	}

	pub fn is_static(&self) -> bool {
		return true;
	}

	pub fn get_name(&self) -> java::lang::String {
		return "valueOf";
	}

	pub fn get_type_parameters(&self) -> java::util::List {
		return Collections::emptyList();
	}

	pub fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier {
		return javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier::Public;
	}

	pub fn get_number_of_specified_exceptions(&self) -> i32 {
		return 0;
	}

	pub fn get_specified_exception(&self, index: i32) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new("The valueOf method of an enum does not throw any exception"));
	}

	pub fn to_ast(&self) -> java::util::Optional {
		return self.enum_declaration.to_ast();
	}

	pub fn to_descriptor(&self) -> java::lang::String {
		return String::format("(Ljava/lang/String;)%s", &self.get_return_type().to_descriptor());
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration for ValueOfMethod {}

impl crate::com::github::javaparser::resolution::declarations::resolved_method_like_declaration::ResolvedMethodLikeDeclaration for ValueOfMethod {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for ValueOfMethod {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for ValueOfMethod {}

impl crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable for ValueOfMethod {}

impl crate::com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier for ValueOfMethod {}

impl crate::com::github::javaparser::symbolsolver::core::resolution::type_variable_resolution_capability::TypeVariableResolutionCapability for ValueOfMethod {}