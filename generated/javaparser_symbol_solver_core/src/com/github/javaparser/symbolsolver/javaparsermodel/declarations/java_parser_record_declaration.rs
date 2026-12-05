use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::body_declaration::BodyDeclaration;
use javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration;
use javaparser_core::com::github::javaparser::ast::body::parameter::Parameter;
use javaparser_core::com::github::javaparser::ast::body::record_declaration::RecordDeclaration;
use javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use javaparser_core::com::github::javaparser::resolution::declarations::*;
use javaparser_core::com::github::javaparser::resolution::logic::method_resolution_capability::MethodResolutionCapability;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::lazy_type::LazyType;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::core::resolution::method_usage_resolution_capability::MethodUsageResolutionCapability;
use crate::com::github::javaparser::symbolsolver::core::resolution::symbol_resolution_capability::SymbolResolutionCapability;
use crate::com::github::javaparser::symbolsolver::core::resolution::type_variable_resolution_capability::TypeVariableResolutionCapability;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_factory::JavaParserFactory;
use crate::com::github::javaparser::symbolsolver::logic::abstract_type_declaration::AbstractTypeDeclaration;
use crate::com::github::javaparser::symbolsolver::resolution::symbol_solver::SymbolSolver;
use java::util::*;
use java::util::stream::Collectors;

// TODO: This is mostly a copy of JavaParserClassDeclaration. Refactor to reduce code duplication.
pub trait JavaParserRecordDeclaration: AbstractTypeDeclaration {
	/// ///
	/// /// Fields
	/// ///
	/// ///
	/// /// Constructors
	/// ///
	/// ///
	/// /// Public methods: from Object
	/// ///
	fn equals(&self, o: &Object) -> bool;
	fn hash_code(&self) -> i32;
	fn to_string(&self) -> String;
	/// ///
	/// /// Public methods: fields
	/// ///
	/// This method returns both the ResolvedFieldDeclarations for the explicit static fields declared in the
	/// record and non-static private fields corresponding to the record parameters. This is done to make
	/// the fields of a record consistent across the various models (since the record parameters are considered
	/// fields by the Java compiler and runtime).
	fn get_all_fields(&self) -> List;
	/// ///
	/// /// Public methods
	/// ///
	fn solve_method(&self, name: &String, parameter_types: &List) -> SymbolReference;
	fn solve_method_as_usage(&self, name: &String, argument_types: &List, invocation_context: &Context, type_parameters: &List) -> Optional;
	/// This method is deprecated because the context is an implementation detail that should not be exposed.
	/// Ideally this method should become private. For this reason all further usages of this method are discouraged.
	fn get_context(&self) -> Context;
	fn get_usage(&self, node: &Node) -> ResolvedType;
	fn get_name(&self) -> String;
	fn get_super_class(&self) -> Optional;
	fn get_interfaces(&self) -> List;
	fn get_all_super_classes(&self) -> List;
	fn get_all_interfaces(&self) -> List;
	fn get_constructors(&self) -> List;
	fn contains_canonical_constructor(&self, constructors: &List) -> bool;
	fn has_directly_annotation(&self, canonical_name: &String) -> bool;
	/*
	     * Returns a set of the declared annotation on this type
	     */
	fn get_declared_annotations(&self) -> Set;
	fn get_package_name(&self) -> String;
	fn get_class_name(&self) -> String;
	fn get_qualified_name(&self) -> String;
	fn is_assignable_by(&self, other: &ResolvedReferenceTypeDeclaration) -> bool;
	fn is_assignable_by(&self, r#type: &ResolvedType) -> bool;
	fn can_be_assigned_to(&self, other: &ResolvedReferenceTypeDeclaration) -> bool;
	/// Resolution should move out of declarations, so that they are pure declarations and the resolution should
	/// work for JavaParser, Reflection and Javassist classes in the same way and not be specific to the three
	/// implementations.
	fn solve_type(&self, name: &String) -> SymbolReference;
	fn solve_method(&self, name: &String, arguments_types: &List, static_only: bool) -> SymbolReference;
	fn solve_symbol(&self, name: &String, type_solver: &TypeSolver) -> SymbolReference;
	fn get_ancestors(&self, accept_incomplete_list: bool) -> List;
	fn is_ancestor(&self, candidate_ancestor: &ResolvedReferenceType, own_qualified_name: &String) -> bool;
	/// This method returns both the explicit methods declared in the record and the implicit getter
	/// methods for the record parameters. This is done for consistency across the various models.
	fn get_declared_methods(&self) -> Set;
	fn get_type_parameters(&self) -> List;
	/// Returns the JavaParser node associated with this JavaParserClassDeclaration.
	/// @return A visitable JavaParser node wrapped by this object.
	fn get_wrapped_node(&self) -> RecordDeclaration;
	fn access_specifier(&self) -> AccessSpecifier;
	fn to_ast(&self) -> Optional;
	/// ///
	/// /// Protected methods
	/// ///
	fn internal_types(&self) -> Set;
	fn container_type(&self) -> Optional;
	/// ///
	/// /// Private methods
	/// ///
	fn to_reference_type(&self, class_or_interface_type: &ClassOrInterfaceType) -> ResolvedReferenceType;
}

pub struct JavaParserRecordDeclaration {
	base: AbstractTypeDeclaration,
	type_solver: TypeSolver,
	wrapped_node: RecordDeclaration,
	java_parser_type_adapter: JavaParserTypeAdapter,
}

impl AbstractTypeDeclaration for JavaParserRecordDeclaration {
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

impl JavaParserRecordDeclaration for JavaParserRecordDeclaration {
	/// ///
	/// /// Fields
	/// ///
	/// ///
	/// /// Constructors
	/// ///
	/// ///
	/// /// Public methods: from Object
	/// ///
	fn equals(&self, o: &Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: JavaParserRecordDeclaration = o as JavaParserRecordDeclaration;
		return self.wrapped_node.equals(that.wrappedNode);
	}
	fn hash_code(&self) -> i32 { self.wrapped_node.hash_code() }
	fn to_string(&self) -> String { "JavaParserClassDeclaration{" + "wrappedNode=" + self.wrapped_node + '}' }
	/// ///
	/// /// Public methods: fields
	/// ///
	/// This method returns both the ResolvedFieldDeclarations for the explicit static fields declared in the
	/// record and non-static private fields corresponding to the record parameters. This is done to make
	/// the fields of a record consistent across the various models (since the record parameters are considered
	/// fields by the Java compiler and runtime).
	fn get_all_fields(&self) -> List {
		let fields: List = self.java_parser_type_adapter.get_fields_for_declared_variables();
		self.get_ancestors(true)?.stream().filter(|ancestor| ancestor.get_type_declaration().isPresent()).forEach(|ancestor| ancestor.get_type_declaration().get().get_all_fields().for_each(|f| {
			fields.add(Anon::new());
		}));
		self.wrapped_node.get_parameters().forEach(|parameter| fields.add(Anon_2::new()));
		return fields;
	}
	/// ///
	/// /// Public methods
	/// ///
	fn solve_method(&self, name: &String, parameter_types: &List) -> SymbolReference {
		let ctx: Context = self.get_context();
		return ctx.solve_method(name, parameter_types, false);
	}
	fn solve_method_as_usage(&self, name: &String, argument_types: &List, invocation_context: &Context, type_parameters: &List) -> Optional { self.get_context().solve_method_as_usage(name, argument_types) }
	/// This method is deprecated because the context is an implementation detail that should not be exposed.
	/// Ideally this method should become private. For this reason all further usages of this method are discouraged.
	fn get_context(&self) -> Context { JavaParserFactory::get_context(self.wrapped_node, self.type_solver)? }
	fn get_usage(&self, node: &Node) -> ResolvedType {
		return Err(UnsupportedOperationException::new());
	}
	fn get_name(&self) -> String { self.wrapped_node.get_name().get_id() }
	fn get_super_class(&self) -> Optional {
		let solved_java_lang_record: ResolvedReferenceTypeDeclaration = self.type_solver.get_solved_java_lang_record()?;
		return Optional::of(ReferenceTypeImpl::new(solved_java_lang_record));
	}
	fn get_interfaces(&self) -> List {
		let interfaces: List = ArrayList::new();
		// TODO FIXME: Remove null check -- should be an empty list...
		if self.wrapped_node.get_implemented_types() != null {
			for t in self.wrapped_node.get_implemented_types() {
				interfaces.add(&self.to_reference_type(t)?);
			}
		}
		return interfaces;
	}
	fn get_all_super_classes(&self) -> List {
		let super_classes: List = ArrayList::new();
		self.get_super_class()?.ifPresent(|super_class| super_classes.add(super_class));
		return super_classes;
	}
	fn get_all_interfaces(&self) -> List { null }
	fn get_constructors(&self) -> List {
		let constructors: List = AstResolutionUtils::get_constructors(self.wrappedNode, self.type_solver, self).stream().filter(|constructor| !(java::lang::instance_of::<DefaultConstructorDeclaration>(constructor))).collect(&Collectors::toList());
		if constructors.isEmpty() || !self.contains_canonical_constructor(constructors) {
			constructors.add(CanonicalRecordConstructor::new(self.wrapped_node, self.type_solver));
		}
		return constructors;
	}
	fn contains_canonical_constructor(&self, constructors: &List) -> bool { constructors.stream().anyMatch(|constructor| {
		if constructor.get_number_of_params() != self.wrapped_node.get_parameters().size() {
			return false;
		}
		for i in 0..constructor.get_number_of_params() {
			if !constructor.get_param(i).get_type().equals(&self.wrapped_node.get_parameter(i).get_type().resolve()) {
				return false;
			}
		}
		return true;
	}) }
	fn has_directly_annotation(&self, canonical_name: &String) -> bool { AstResolutionUtils::has_directly_annotation(self.wrapped_node, self.type_solver, canonical_name)? }
	/*
	     * Returns a set of the declared annotation on this type
	     */
	fn get_declared_annotations(&self) -> Set { self.java_parser_type_adapter.get_declared_annotations() }
	fn get_package_name(&self) -> String { self.java_parser_type_adapter.get_package_name() }
	fn get_class_name(&self) -> String { self.java_parser_type_adapter.get_class_name() }
	fn get_qualified_name(&self) -> String { self.java_parser_type_adapter.get_qualified_name() }
	fn is_assignable_by(&self, other: &ResolvedReferenceTypeDeclaration) -> bool { self.java_parser_type_adapter.is_assignable_by(other) }
	fn is_assignable_by(&self, other: &ResolvedReferenceTypeDeclaration) -> bool { self.java_parser_type_adapter.is_assignable_by(other) }
	fn can_be_assigned_to(&self, other: &ResolvedReferenceTypeDeclaration) -> bool {
		let other_name: String = other.get_qualified_name();
		// Records cannot be extended
		if other_name.equals(&self.get_qualified_name()) {
			return true;
		}
		if JAVA_LANG_RECORD.equals(other_name) {
			return true;
		}
		// Enum implements Comparable and Serializable
		if other_name.equals(JAVA_LANG_COMPARABLE) {
			return true;
		}
		if other_name.equals(JAVA_IO_SERIALIZABLE) {
			return true;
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
		return other.is_java_lang_object();
	}
	/// Resolution should move out of declarations, so that they are pure declarations and the resolution should
	/// work for JavaParser, Reflection and Javassist classes in the same way and not be specific to the three
	/// implementations.
	fn solve_type(&self, name: &String) -> SymbolReference {
		if self.wrappedNode.get_name().get_id().equals(name) {
			return SymbolReference::solved(self);
		}
		let r#ref: SymbolReference<ResolvedTypeDeclaration> = self.java_parser_type_adapter.solve_type(name)?;
		if r#ref.is_solved() {
			return r#ref;
		}
		let prefix: String = self.wrapped_node.get_name().as_string() + ".";
		if name.startsWith(prefix) && name.length() > prefix.length() {
			return JavaParserRecordDeclaration::new(self.wrappedNode, self.type_solver).solve_type(&name.substring(&prefix.length()))?;
		}
		return self.get_context()?.get_parent().orElseThrow(|| RuntimeException::new("Parent context unexpectedly empty.")).solve_type(name);
	}
	/// ///
	/// /// Public methods
	/// ///
	fn solve_method(&self, name: &String, parameter_types: &List) -> SymbolReference {
		let ctx: Context = self.get_context();
		return ctx.solve_method(name, parameter_types, false);
	}
	fn solve_symbol(&self, name: &String, type_solver: &TypeSolver) -> SymbolReference { self.get_context()?.solve_symbol(name) }
	fn get_ancestors(&self, accept_incomplete_list: bool) -> List {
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
	fn is_ancestor(&self, candidate_ancestor: &ResolvedReferenceType, own_qualified_name: &String) -> bool {
		let resolved_reference_type_declaration: Optional = candidate_ancestor.get_type_declaration();
		if resolved_reference_type_declaration.isPresent() {
			let rtd: ResolvedTypeDeclaration = resolved_reference_type_declaration.get().as_type();
			// do not consider an inner or nested class as an ancestor
			return !rtd.has_internal_type(own_qualified_name)?;
		}
		return false;
	}
	/// This method returns both the explicit methods declared in the record and the implicit getter
	/// methods for the record parameters. This is done for consistency across the various models.
	fn get_declared_methods(&self) -> Set {
		let methods: Set = HashSet::new();
		for member in self.wrapped_node.get_members() {
			if java::lang::instance_of::<MethodDeclaration>(member) {
				methods.add(JavaParserMethodDeclaration::new(member as MethodDeclaration, self.type_solver));
			}
		}
		for parameter in self.wrapped_node.get_parameters() {
			methods.add(ImplicitGetterMethod::new(parameter, self.wrapped_node, self.type_solver));
		}
		return methods;
	}
	fn get_type_parameters(&self) -> List { self.wrappedNode.get_type_parameters().stream().map(|tp| JavaParserTypeParameter::new(tp, self.type_solver)).collect(&Collectors::toList()) }
	/// Returns the JavaParser node associated with this JavaParserClassDeclaration.
	/// @return A visitable JavaParser node wrapped by this object.
	fn get_wrapped_node(&self) -> RecordDeclaration { self.wrapped_node }
	fn access_specifier(&self) -> AccessSpecifier { self.wrapped_node.get_access_specifier() }
	fn to_ast(&self) -> Optional { Optional::of(self.wrapped_node) }
	/// ///
	/// /// Protected methods
	/// ///
	fn internal_types(&self) -> Set { self.java_parser_type_adapter.internal_types() }
	fn container_type(&self) -> Optional { self.java_parser_type_adapter.container_type() }
	/// ///
	/// /// Private methods
	/// ///
	fn to_reference_type(&self, class_or_interface_type: &ClassOrInterfaceType) -> ResolvedReferenceType {
		let mut class_name: String = class_or_interface_type.get_name().get_id();
		if class_or_interface_type.get_scope().isPresent() {
			// look for the qualified name (for example class of type Rectangle2D.Double)
			class_name = class_or_interface_type.get_scope().get().to_string()? + "." + class_name;
		}
		// Since this is used to resolve reference to "extended" and "implemented" types, and since these type
		// references
		// should not be resolved against member types of the current type, we resolve based on the context containing
		// the class declaration.
		// TODO: solveType with type arguments
		let mut r#ref: SymbolReference<ResolvedTypeDeclaration> = self.get_context()?.get_parent().orElseThrow(|| RuntimeException::new("Parent context unexpectedly empty.")).solve_type(class_name);
		// TODO: solveType with type arguments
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

impl JavaParserRecordDeclaration {
	pub fn new(wrapped_node: &RecordDeclaration, type_solver: &TypeSolver) -> JavaParserRecordDeclaration {
		let mut self_ = JavaParserRecordDeclaration {
			base: AbstractTypeDeclaration::new(),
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

impl ResolvedRecordDeclaration for JavaParserRecordDeclaration {}

impl ResolvedReferenceTypeDeclaration for JavaParserRecordDeclaration {}

impl ResolvedTypeDeclaration for JavaParserRecordDeclaration {}

impl ResolvedDeclaration for JavaParserRecordDeclaration {}

impl AssociableToAST for JavaParserRecordDeclaration {}

impl ResolvedTypeParametrizable for JavaParserRecordDeclaration {}

impl ResolvedTypeParametrizable for JavaParserRecordDeclaration {}

impl HasAccessSpecifier for JavaParserRecordDeclaration {}

impl MethodResolutionCapability for JavaParserRecordDeclaration {}

impl MethodUsageResolutionCapability for JavaParserRecordDeclaration {}

impl SymbolResolutionCapability for JavaParserRecordDeclaration {}

impl ResolvedReferenceTypeDeclaration for JavaParserRecordDeclaration {}

impl ResolvedTypeDeclaration for JavaParserRecordDeclaration {}

impl ResolvedDeclaration for JavaParserRecordDeclaration {}

impl AssociableToAST for JavaParserRecordDeclaration {}

impl ResolvedTypeParametrizable for JavaParserRecordDeclaration {}

struct Anon;

impl Anon {
	pub fn access_specifier(&self) -> AccessSpecifier {
		return f.access_specifier();
	}

	pub fn get_name(&self) -> String {
		return f.get_name();
	}

	pub fn get_type(&self) -> ResolvedType {
		return ancestor.use_this_type_parameters_on_the_given_type(&f.get_type());
	}

	pub fn is_static(&self) -> bool {
		return f.is_static();
	}

	pub fn is_volatile(&self) -> bool {
		return f.is_volatile();
	}

	pub fn declaring_type(&self) -> ResolvedTypeDeclaration {
		return f.declaring_type();
	}

	pub fn to_ast(&self) -> Optional {
		return f.to_ast();
	}
}

struct Anon_2;

impl Anon_2 {
	pub fn is_static(&self) -> bool {
		return false;
	}

	pub fn is_volatile(&self) -> bool {
		return false;
	}

	pub fn declaring_type(&self) -> ResolvedTypeDeclaration {
		return wrapped_node.resolve();
	}

	pub fn access_specifier(&self) -> AccessSpecifier {
		return javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier::Private;
	}

	pub fn get_type(&self) -> ResolvedType {
		return parameter.get_type().resolve();
	}

	pub fn get_name(&self) -> String {
		return parameter.get_name_as_string();
	}
}

pub struct ImplicitGetterMethod {
	corresponding_parameter: Parameter,
	record_declaration: RecordDeclaration,
	type_solver: TypeSolver,
}

impl ImplicitGetterMethod {
	pub fn new(corresponding_parameter: &Parameter, record_declaration: &RecordDeclaration, type_solver: &TypeSolver) -> ImplicitGetterMethod {
		let mut self_ = ImplicitGetterMethod {
			corresponding_parameter: null,
			record_declaration: null,
			type_solver: null,
		};

		self_.correspondingParameter = corresponding_parameter;
		self_.recordDeclaration = record_declaration;
		self_.typeSolver = type_solver;
		self_
	}

	pub fn access_specifier(&self) -> AccessSpecifier {
		return javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier::Public;
	}

	pub fn get_name(&self) -> String {
		return self.corresponding_parameter.get_name_as_string();
	}

	pub fn get_return_type(&self) -> ResolvedType {
		return self.corresponding_parameter.get_type().resolve();
	}

	pub fn is_abstract(&self) -> bool {
		return false;
	}

	pub fn is_default_method(&self) -> bool {
		return false;
	}

	pub fn is_static(&self) -> bool {
		return false;
	}

	pub fn to_descriptor(&self) -> String {
		return String::format("()%s", &self.get_return_type().to_descriptor());
	}

	pub fn declaring_type(&self) -> ResolvedReferenceTypeDeclaration {
		return self.record_declaration.resolve();
	}

	pub fn get_number_of_params(&self) -> i32 {
		return 0;
	}

	pub fn get_param(&self, i: i32) -> ResolvedParameterDeclaration {
		return Err(UnsupportedOperationException::new("Implicit record getter methods do not have parameters"));
	}

	pub fn get_number_of_specified_exceptions(&self) -> i32 {
		return 0;
	}

	pub fn get_specified_exception(&self, index: i32) -> ResolvedType {
		return Err(UnsupportedOperationException::new("Implicit record getter methods do not throw exceptions"));
	}

	pub fn get_type_parameters(&self) -> List {
		return Collections::emptyList();
	}

	pub fn resolve_type_variables(&self, context: &Context, parameter_types: &List) -> MethodUsage {
		return MethodUsage::new(self);
	}

	pub fn to_ast(&self) -> Optional {
		return Optional::of(self.record_declaration);
	}
}

impl ResolvedMethodDeclaration for ImplicitGetterMethod {}

impl ResolvedMethodLikeDeclaration for ImplicitGetterMethod {}

impl ResolvedDeclaration for ImplicitGetterMethod {}

impl AssociableToAST for ImplicitGetterMethod {}

impl ResolvedTypeParametrizable for ImplicitGetterMethod {}

impl HasAccessSpecifier for ImplicitGetterMethod {}

impl TypeVariableResolutionCapability for ImplicitGetterMethod {}

pub struct CanonicalRecordConstructor {
	record_declaration: RecordDeclaration,
	type_solver: TypeSolver,
}

impl CanonicalRecordConstructor {
	pub fn new(record_declaration: &RecordDeclaration, type_solver: &TypeSolver) -> CanonicalRecordConstructor {
		let mut self_ = CanonicalRecordConstructor {
			record_declaration: null,
			type_solver: null,
		};

		self_.recordDeclaration = record_declaration;
		self_.typeSolver = type_solver;
		self_
	}

	pub fn access_specifier(&self) -> AccessSpecifier {
		return javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier::Public;
	}

	pub fn declaring_type(&self) -> ResolvedReferenceTypeDeclaration {
		return self.record_declaration.resolve();
	}

	pub fn get_number_of_params(&self) -> i32 {
		return self.record_declaration.get_parameters().size();
	}

	pub fn get_param(&self, i: i32) -> ResolvedParameterDeclaration {
		// TODO: Should this be a copy?
		return self.record_declaration.get_parameters().get(i).resolve();
	}

	pub fn get_number_of_specified_exceptions(&self) -> i32 {
		return 0;
	}

	pub fn get_specified_exception(&self, index: i32) -> ResolvedType {
		return Err(UnsupportedOperationException::new("The canonical record constructor does not throw any exceptions"));
	}

	pub fn get_name(&self) -> String {
		return self.record_declaration.get_name_as_string();
	}

	pub fn get_type_parameters(&self) -> List {
		return Collections::emptyList();
	}
}

impl ResolvedConstructorDeclaration for CanonicalRecordConstructor {}

impl ResolvedMethodLikeDeclaration for CanonicalRecordConstructor {}

impl ResolvedDeclaration for CanonicalRecordConstructor {}

impl AssociableToAST for CanonicalRecordConstructor {}

impl ResolvedTypeParametrizable for CanonicalRecordConstructor {}

impl HasAccessSpecifier for CanonicalRecordConstructor {}