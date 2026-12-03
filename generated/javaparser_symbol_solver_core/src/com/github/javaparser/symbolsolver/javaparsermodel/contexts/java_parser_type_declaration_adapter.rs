use crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::class_or_interface_declaration_context::ClassOrInterfaceDeclarationContext::JAVA_BASE_MODULE_NAME;
use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::ast::node_list::NodeList;
use javaparser_core::com::github::javaparser::ast::body::body_declaration::BodyDeclaration;
use javaparser_core::com::github::javaparser::ast::body::type_declaration::TypeDeclaration;
use javaparser_core::com::github::javaparser::ast::node_types::node_with_extends::NodeWithExtends;
use javaparser_core::com::github::javaparser::ast::node_types::node_with_implements::NodeWithImplements;
use javaparser_core::com::github::javaparser::ast::node_types::node_with_type_arguments::NodeWithTypeArguments;
use javaparser_core::com::github::javaparser::ast::node_types::node_with_type_parameters::NodeWithTypeParameters;
use javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use javaparser_core::com::github::javaparser::ast::r#type::r#type::Type;
use javaparser_core::com::github::javaparser::ast::r#type::type_parameter::TypeParameter;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations;
use javaparser_core::com::github::javaparser::resolution::logic::constructor_resolution_logic::ConstructorResolutionLogic;
use javaparser_core::com::github::javaparser::resolution::logic::method_resolution_logic::MethodResolutionLogic;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_factory::JavaParserFactory;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_type_parameter::JavaParserTypeParameter;
use java::util::List;
use java::util::Optional;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
pub struct JavaParserTypeDeclarationAdapter {
	wrapped_node: javaparser_core::com::github::javaparser::ast::body::type_declaration::TypeDeclaration,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	context: javaparser_core::com::github::javaparser::resolution::context::Context,
	type_declaration: javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration,
}

impl JavaParserTypeDeclarationAdapter {
	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::body::type_declaration::TypeDeclaration, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver, type_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration, context: &javaparser_core::com::github::javaparser::resolution::context::Context) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::java_parser_type_declaration_adapter::JavaParserTypeDeclarationAdapter {
		let mut self_ = JavaParserTypeDeclarationAdapter {
			wrapped_node: null,
			type_solver: null,
			context: null,
			type_declaration: null,
		};

		self_.wrappedNode = wrapped_node;
		self_.typeSolver = type_solver;
		self_.typeDeclaration = type_declaration;
		self_.context = context;
		self_
	}

	/// @deprecated Consider using {@link #solveType(String, List)} to consider type arguments.
	pub fn solve_type(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return self.solve_type(name, null);
	}

	pub fn solve_type(&self, name: &java::lang::String, type_arguments: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		if self.wrappedNode.get_name().get_id().equals(name) {
			return SymbolReference::solved(&JavaParserFacade::get(self.type_solver).get_type_declaration(self.wrapped_node));
		}
		if self.wrappedNode.is_class_or_interface_declaration() && self.wrappedNode.as_class_or_interface_declaration()?.is_compact() {
			// Compact classes implicitly import the java.base module. To avoid having to add this import explicitly,
			// first check if the class is compact and then try to solve the given type in the java.base module.
			let maybe_solved: SymbolReference<ResolvedReferenceTypeDeclaration> = self.type_solver.try_to_solve_type_in_module(crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::class_or_interface_declaration_context::ClassOrInterfaceDeclarationContext::JAVA_BASE_MODULE_NAME, name);
			if maybe_solved.is_solved() {
				return SymbolReference::solved(maybe_solved.get_corresponding_declaration() as ResolvedTypeDeclaration);
			}
		}
		// Internal classes
		for member in self.wrappedNode.get_members() {
			if member.is_type_declaration() {
				let internal_type: TypeDeclaration<?> = member.as_type_declaration()?;
				if internal_type.get_name().get_id().equals(name) && self.compare_type_parameters(internal_type, type_arguments) {
					return SymbolReference::solved(&JavaParserFacade::get(self.type_solver).get_type_declaration(internal_type));
				}
				if name.startsWith(self.wrapped_node.get_name().get_id() + "." + internal_type.get_name().get_id()) {
					return JavaParserFactory::get_context(internal_type, self.type_solver)?.solve_type(&name.substring(self.wrapped_node.get_name().get_id().length() + 1), type_arguments);
				}
				if name.startsWith(internal_type.get_name().get_id() + ".") {
					return JavaParserFactory::get_context(internal_type, self.type_solver)?.solve_type(&name.substring(internal_type.get_name().get_id().length() + 1), type_arguments);
				}
			}
		}
		// Before checking the ancestors of the node,
		// it is necessary to check that the name to be resolved is not declared in the compilation unit.
		// An example is provided in the issue https://github.com/javaparser/javaparser/issues/3214
		let symbol_ref: SymbolReference<ResolvedTypeDeclaration> = self.context.get_parent().orElseThrow(|| RuntimeException::new("Parent context unexpectedly empty.")).solve_type(name, type_arguments);
		if symbol_ref.is_solved() {
			return symbol_ref;
		}
		// Check if is a type parameter
		if java::lang::instance_of::<NodeWithTypeParameters>(self.wrapped_node) {
			let node_with_type_parameters: NodeWithTypeParameters<?> = self.wrapped_node as NodeWithTypeParameters<?>;
			for ast_tp_raw in node_with_type_parameters.get_type_parameters() {
				if ast_tp_raw.get_name().get_id().equals(name) {
					return SymbolReference::solved(JavaParserTypeParameter::new(ast_tp_raw, self.type_solver));
				}
			}
		}
		// Check if the node implements other types
		if java::lang::instance_of::<NodeWithImplements>(self.wrapped_node) {
			let node_with_implements: NodeWithImplements<?> = self.wrapped_node as NodeWithImplements<?>;
			for implemented_type in node_with_implements.get_implemented_types() {
				if implemented_type.get_name().get_id().equals(name) {
					return self.context.get_parent().orElseThrow(|| RuntimeException::new("Parent context unexpectedly empty.")).solve_type(&implemented_type.get_name_with_scope(), type_arguments);
				}
			}
		}
		// Check if the node extends other types
		if java::lang::instance_of::<NodeWithExtends>(self.wrapped_node) {
			let node_with_extends: NodeWithExtends<?> = self.wrapped_node as NodeWithExtends<?>;
			for extended_type in node_with_extends.get_extended_types() {
				if extended_type.get_name().get_id().equals(name) && self.compare_type_arguments(extended_type, type_arguments) {
					return self.context.get_parent().orElseThrow(|| RuntimeException::new("Parent context unexpectedly empty.")).solve_type(&extended_type.get_name_with_scope(), type_arguments);
				}
			}
		}
		// Looking at extended classes and implemented interfaces
		let type_name: String = if self.is_composite_name(name) { self.inner_most_part_of_name(name) } else { name };
		let r#type: ResolvedTypeDeclaration = self.check_ancestors_for_type(type_name, self.typeDeclaration);
		if r#type != null {
			return SymbolReference::solved(r#type);
		}
		return SymbolReference::unsolved();
	}

	fn is_composite_name(&self, name: &java::lang::String) -> bool {
		return name.indexOf('.') > -1;
	}

	fn inner_most_part_of_name(&self, name: &java::lang::String) -> java::lang::String {
		return if self.is_composite_name(name) { name.substring(name.lastIndexOf(".") + 1) } else { name };
	}

	fn outer_most_part_of_name(&self, name: &java::lang::String) -> java::lang::String {
		return if self.is_composite_name(name) { name.substring(0, &name.lastIndexOf(".")) } else { name };
	}

	fn compare_types<T: javaparser_core::com::github::javaparser::ast::node_types::node_with_type_arguments::NodeWithTypeArguments>(&self, types: &java::util::List, resolved_type_arguments: &java::util::List) -> bool {
		// If the user want's to solve the type without having prior knowledge of the type arguments.
		if resolved_type_arguments == null {
			return true;
		}
		return types.size() == resolved_type_arguments.size();
	}

	fn compare_type_arguments<T: javaparser_core::com::github::javaparser::ast::node_types::node_with_type_arguments::NodeWithTypeArguments>(&self, r#type: T, resolved_type_arguments: &java::util::List) -> bool {
		return self.compare_types(&r#type.get_type_arguments().orElse(NodeList::new()), resolved_type_arguments);
	}

	fn compare_type_parameters<T: javaparser_core::com::github::javaparser::ast::node_types::node_with_type_parameters::NodeWithTypeParameters>(&self, r#type: T, resolved_type_arguments: &java::util::List) -> bool {
		return self.compare_types(&r#type.get_type_parameters(), resolved_type_arguments);
	}

	fn compare_type_parameters(&self, type_declaration: &javaparser_core::com::github::javaparser::ast::body::type_declaration::TypeDeclaration, resolved_type_arguments: &java::util::List) -> bool {
		if java::lang::instance_of::<NodeWithTypeParameters>(type_declaration) {
			return self.compare_type_parameters(type_declaration as NodeWithTypeParameters<?>, resolved_type_arguments);
		}
		return true;
	}

	/// Recursively checks the ancestors of the {@param declaration} if an internal type is declared with a name equal
	/// to {@param name}.
	/// TODO: Edit to remove return of null (favouring a return of optional)
	/// @return A ResolvedTypeDeclaration matching the {@param name}, null otherwise
	fn check_ancestors_for_type(&self, name: &java::lang::String, declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration {
		for ancestor in declaration.get_ancestors(true) {
			let r0 = 'try0: {
				// TODO: Figure out if it is appropriate to remove the orElseThrow() -- if so, how...
				let ancestor_reference_type_declaration: ResolvedReferenceTypeDeclaration = ancestor.get_type_declaration().orElseThrow(|| RuntimeException::new("TypeDeclaration unexpectedly empty."));
				for internal_type_declaration in match ancestor_reference_type_declaration.internal_types() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				} {
					let mut visible: bool = true;
					if java::lang::instance_of::<ResolvedReferenceTypeDeclaration>(internal_type_declaration) {
						let resolved_reference_type_declaration: ResolvedReferenceTypeDeclaration = match internal_type_declaration.as_reference_type() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
						if java::lang::instance_of::<HasAccessSpecifier>(resolved_reference_type_declaration) {
							visible = (resolved_reference_type_declaration as HasAccessSpecifier).access_specifier() != javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier::Private;
						}
					}
					if internal_type_declaration.get_name().equals(name) {
						if visible {
							return internal_type_declaration;
						}
						unimplemented!();
					}
				}
				// check recursively the ancestors of this ancestor
				let ancestor_type_declaration: ResolvedTypeDeclaration = match self.check_ancestors_for_type(name, ancestor_reference_type_declaration) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
				if ancestor_type_declaration != null {
					return ancestor_type_declaration;
				}
				break 'try0 Ok(());
			};
			match r0 {
				Err(e) if java::lang::instance_of::<UnsupportedOperationException>(e) => {// just continue using the next ancestor
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		// FIXME -- Avoid returning null.
		unimplemented!();
	}

	pub fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		// Begin by locating methods declared "here"
		let candidate_methods: List = self.type_declaration.get_declared_methods().stream().filter(|m| m.get_name().equals(name)).filter(|m| !static_only || m.is_static()).collect(&Collectors::toList());
		// recursion).
		if !self.type_declaration.is_java_lang_object() {
			for ancestor in self.type_declaration.get_ancestors(true) {
				let ancestor_type_declaration: Optional = ancestor.get_type_declaration();
				// Avoid recursion on self
				if ancestor.get_type_declaration().isPresent() && self.type_declaration != ancestor_type_declaration.get() {
					// Consider methods declared on self
					candidate_methods.addAll(&ancestor.get_all_methods_visible_to_inheritors().stream().filter(|m| m.get_name().equals(name)).collect(&Collectors::toList()));
					// consider methods from superclasses and only default methods from interfaces :
					// not true, we should keep abstract as a valid candidate
					// abstract are removed in MethodResolutionLogic.isApplicable is necessary
					let res: SymbolReference<ResolvedMethodDeclaration> = MethodResolutionLogic::solve_method_in_type(&ancestor_type_declaration.get(), name, arguments_types, static_only)?;
					if res.is_solved() {
						candidate_methods.add(&res.get_corresponding_declaration());
					}
				}
			}
		}
		// We also want to avoid infinite recursion when handling static imports - see issue #4358
		if candidate_methods.isEmpty() && !static_only {
			let parent_solution: SymbolReference<ResolvedMethodDeclaration> = self.context.get_parent().orElseThrow(|| RuntimeException::new("Parent context unexpectedly empty.")).solve_method(name, arguments_types, static_only);
			if parent_solution.is_solved() {
				candidate_methods.add(&parent_solution.get_corresponding_declaration());
			}
		}
		// if is interface and candidate method list is empty, we should check the Object Methods
		if candidate_methods.isEmpty() && self.type_declaration.is_interface() {
			let res: SymbolReference<ResolvedMethodDeclaration> = MethodResolutionLogic::solve_method_in_type(&self.type_solver.get_solved_java_lang_object()?, name, arguments_types, false)?;
			if res.is_solved() {
				candidate_methods.add(&res.get_corresponding_declaration());
			}
		}
		return MethodResolutionLogic::find_most_applicable(candidate_methods, name, arguments_types, self.type_solver)?;
	}

	pub fn solve_constructor(&self, arguments_types: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		if java::lang::instance_of::<ResolvedClassDeclaration>(self.type_declaration) {
			return ConstructorResolutionLogic::find_most_applicable(&self.type_declaration.get_constructors(), arguments_types, self.type_solver)?;
		}
		return SymbolReference::unsolved();
	}
}