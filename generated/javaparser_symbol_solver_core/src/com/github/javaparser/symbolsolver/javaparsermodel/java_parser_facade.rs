use javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demandParentNode;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference::solved;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference::unsolved;
use javaparser_core::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use javaparser_core::com::github::javaparser::ast::data_key::DataKey;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::node_list::NodeList;
use javaparser_core::com::github::javaparser::ast::body;
use javaparser_core::com::github::javaparser::ast::expr;
use javaparser_core::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt;
use javaparser_core::com::github::javaparser::ast::stmt::for_each_stmt::ForEachStmt;
use javaparser_core::com::github::javaparser::ast::stmt::return_stmt::ReturnStmt;
use javaparser_core::com::github::javaparser::ast::r#type::r#type::Type;
use javaparser_core::com::github::javaparser::resolution;
use javaparser_core::com::github::javaparser::resolution::declarations;
use javaparser_core::com::github::javaparser::resolution::logic::constructor_resolution_logic::ConstructorResolutionLogic;
use javaparser_core::com::github::javaparser::resolution::logic::method_resolution_logic::MethodResolutionLogic;
use javaparser_core::com::github::javaparser::resolution::model::lambda_argument_type_placeholder::LambdaArgumentTypePlaceholder;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::java_symbol_solver::JavaSymbolSolver;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::field_access_context::FieldAccessContext;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_anonymous_class_declaration::JavaParserAnonymousClassDeclaration;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_enum_declaration::JavaParserEnumDeclaration;
use crate::com::github::javaparser::symbolsolver::resolution::symbol_solver::SymbolSolver;
use crate::com::github::javaparser::symbolsolver::resolution::typesolvers::reflection_type_solver::ReflectionTypeSolver;
use javaparser_core::com::github::javaparser::utils::log::Log;
use java::util;
use java::util::stream::Collectors;

/// Class to be used by final users to solve symbols for JavaParser ASTs.
/// @author Federico Tomassetti
pub struct JavaParserFacade {
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	type_extractor: crate::com::github::javaparser::symbolsolver::javaparsermodel::type_extractor::TypeExtractor,
	symbol_solver: javaparser_core::com::github::javaparser::resolution::solver::Solver,
	symbol_resolver: javaparser_core::com::github::javaparser::resolution::symbol_resolver::SymbolResolver,
	failure_handler: crate::com::github::javaparser::symbolsolver::javaparsermodel::failure_handler::FailureHandler,
}

impl JavaParserFacade {
	// Start of static class
	/// Note that the addition of the modifier {@code synchronized} is specific and directly in response to issue #2668.
	/// <br>This <strong>MUST NOT</strong> be misinterpreted as a signal that JavaParser is safe to use within a multi-threaded environment.
	/// <br>
	/// <br>Additional discussion and context from a user attempting multithreading can be found within issue #2671 .
	/// <br>
	/// @see <a href="https://github.com/javaparser/javaparser/issues/2668">https://github.com/javaparser/javaparser/issues/2668</a>
	/// @see <a href="https://github.com/javaparser/javaparser/issues/2671">https://github.com/javaparser/javaparser/issues/2671</a>
	pub fn get(type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade {
		return crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::instances.computeIfAbsent(&type_solver.get_root(), JavaParserFacade::new);
	}

	/// This method is used to clear internal caches for the sake of releasing memory.
	pub fn clear_instances() {
		crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::instances.clear();
	}

	fn new(type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade {
		let mut self_ = JavaParserFacade {
			type_solver: null,
			type_extractor: null,
			symbol_solver: null,
			symbol_resolver: null,
			failure_handler: null,
		};

		self_.typeSolver = type_solver.get_root();
		self_.symbolSolver = SymbolSolver::new(type_solver);
		self_.typeExtractor = TypeExtractor::new(self_.typeSolver, self_);
		self_.failureHandler = FailureHandler::new();
		self_.symbolResolver = JavaSymbolSolver::new(self_.typeSolver);
		self_
	}

	// End of static class
	pub fn get_type_solver(&self) -> javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver {
		return self.type_solver;
	}

	pub fn get_symbol_solver(&self) -> javaparser_core::com::github::javaparser::resolution::solver::Solver {
		return self.symbol_solver;
	}

	pub fn solve(&self, name_expr: &javaparser_core::com::github::javaparser::ast::expr::name_expr::NameExpr) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return self.symbol_solver.solve_symbol(&name_expr.get_name().get_id(), name_expr);
	}

	pub fn solve(&self, name_expr: &javaparser_core::com::github::javaparser::ast::expr::simple_name::SimpleName) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return self.symbol_solver.solve_symbol(&name_expr.get_id(), name_expr);
	}

	pub fn solve(&self, expr: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return expr.to_name_expr().map(self::solve).orElseThrow(|| IllegalArgumentException::new(&expr.getClass().getCanonicalName()));
	}

	pub fn solve(&self, method_call_expr: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return self.solve(method_call_expr, true);
	}

	pub fn solve(&self, method_reference_expr: &javaparser_core::com::github::javaparser::ast::expr::method_reference_expr::MethodReferenceExpr) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return self.solve(method_reference_expr, true);
	}

	pub fn solve(&self, object_creation_expr: &javaparser_core::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return self.solve(object_creation_expr, true);
	}

	pub fn solve(&self, explicit_constructor_invocation_stmt: &javaparser_core::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return self.solve(explicit_constructor_invocation_stmt, true);
	}

	pub fn solve(&self, explicit_constructor_invocation_stmt: &javaparser_core::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt, solve_lambdas: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		// Constructor invocation must exist within a class (not interface).
		let opt_ancestor_class_or_interface_node: Optional = explicit_constructor_invocation_stmt.find_ancestor(java::lang::class_of::<ClassOrInterfaceDeclaration>());
		if !opt_ancestor_class_or_interface_node.isPresent() {
			return javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference::unsolved();
		}
		let class_or_interface_node: ClassOrInterfaceDeclaration = opt_ancestor_class_or_interface_node.get();
		let resolved_class_node: ResolvedReferenceTypeDeclaration = class_or_interface_node.resolve();
		if !resolved_class_node.is_class() {
			return Err(IllegalStateException::new("Expected to be a class -- cannot call this() or super() within an interface."));
		}
		let mut type_decl: ResolvedTypeDeclaration = null;
		if explicit_constructor_invocation_stmt.is_this() {
			// this()
			type_decl = resolved_class_node.as_reference_type();
		} else {
			// super()
			let super_class: Optional = resolved_class_node.as_class()?.get_super_class();
			if super_class.isPresent() && super_class.get().get_type_declaration().isPresent() {
				type_decl = super_class.get().get_type_declaration().get();
			}
		}
		if type_decl == null {
			return javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference::unsolved();
		}
		// Solve each of the arguments being passed into this constructor invocation.
		let argument_types: List = LinkedList::new();
		let placeholders: List = LinkedList::new();
		self.solve_arguments(explicit_constructor_invocation_stmt, &explicit_constructor_invocation_stmt.get_arguments(), solve_lambdas, argument_types, placeholders)?;
		// Determine which constructor is referred to, and return it.
		let res: SymbolReference<ResolvedConstructorDeclaration> = ConstructorResolutionLogic::find_most_applicable(&(type_decl as ResolvedClassDeclaration).get_constructors(), argument_types, self.type_solver)?;
		for placeholder in placeholders {
			placeholder.set_method(res);
		}
		return res;
	}

	pub fn solve(&self, node: &javaparser_core::com::github::javaparser::ast::expr::this_expr::ThisExpr) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		// If 'this' is prefixed by a class eg. MyClass.this
		if node.get_type_name().isPresent() {
			// Get the class name
			let class_name: String = node.get_type_name().get().as_string();
			// Attempt to resolve using a typeSolver
			let clazz: SymbolReference<ResolvedReferenceTypeDeclaration> = self.type_solver.try_to_solve_type(class_name);
			if clazz.is_solved() {
				return javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference::solved(&clazz.get_corresponding_declaration());
			}
			// Attempt to resolve locally in Compilation unit
			let cu: Optional = node.find_ancestor(java::lang::class_of::<CompilationUnit>());
			if cu.isPresent() {
				let class_by_name: Optional = cu.get().get_class_by_name(class_name);
				if class_by_name.isPresent() {
					return javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference::solved(&self.get_type_declaration(&class_by_name.get()));
				}
			}
		}
		return javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference::solved(&self.get_type_declaration(&self.find_containing_type_decl_or_object_creation_expr(node)));
	}

	/// Given a constructor call find out to which constructor declaration it corresponds.
	pub fn solve(&self, object_creation_expr: &javaparser_core::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr, solve_lambdas: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let argument_types: List = LinkedList::new();
		let placeholders: List = LinkedList::new();
		self.solve_arguments(object_creation_expr, &object_creation_expr.get_arguments(), solve_lambdas, argument_types, placeholders)?;
		let mut type_decl: ResolvedReferenceTypeDeclaration = null;
		if object_creation_expr.get_anonymous_class_body().isPresent() {
			type_decl = JavaParserAnonymousClassDeclaration::new(object_creation_expr, self.type_solver);
		} else {
			let class_decl: ResolvedType = JavaParserFacade::get(self.type_solver).convert(&object_creation_expr.get_type(), object_creation_expr);
			if class_decl.is_reference_type() && class_decl.as_reference_type()?.get_type_declaration().isPresent() {
				type_decl = class_decl.as_reference_type()?.get_type_declaration().get();
			}
		}
		if type_decl == null {
			return javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference::unsolved();
		}
		let res: SymbolReference<ResolvedConstructorDeclaration> = ConstructorResolutionLogic::find_most_applicable(&type_decl.get_constructors(), argument_types, self.type_solver)?;
		for placeholder in placeholders {
			placeholder.set_method(res);
		}
		return res;
	}

	fn solve_arguments(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node, args: &javaparser_core::com::github::javaparser::ast::node_list::NodeList, solve_lambdas: bool, argument_types: &java::util::List, placeholders: &java::util::List) /* thrown(java.lang.IllegalArgumentException | java.lang.IllegalStateException | java.lang.RuntimeException) */ {
		let mut i: i32 = 0;
		for parameter_value in args {
			while java::lang::instance_of::<EnclosedExpr>(parameter_value) {
				parameter_value = (parameter_value as EnclosedExpr).get_inner();
			}
			// so this information is added to the `LambdaArgumentTypePlaceholder` in the block below.
			if parameter_value.is_lambda_expr() {
				let lambda_expr: LambdaExpr = parameter_value.as_lambda_expr()?;
				let mut body_block_has_explicit_non_void_return: Optional;
				if !lambda_expr.get_body().is_block_stmt() {
					body_block_has_explicit_non_void_return = Optional::empty();
				} else {
					let explicit_return: Optional = lambda_expr.get_body().find_first(java::lang::class_of::<ReturnStmt>())?;
					if explicit_return.isPresent() {
						body_block_has_explicit_non_void_return = Optional::of(&explicit_return.get().get_expression().isPresent());
					} else {
						body_block_has_explicit_non_void_return = Optional::of(false);
					}
				}
				let placeholder: LambdaArgumentTypePlaceholder = LambdaArgumentTypePlaceholder::new(i, &lambda_expr.get_parameters().size(), body_block_has_explicit_non_void_return);
				argument_types.add(placeholder);
				placeholders.add(placeholder);
			} else if parameter_value.is_method_reference_expr() {
				let placeholder: LambdaArgumentTypePlaceholder = LambdaArgumentTypePlaceholder::new(i);
				argument_types.add(placeholder);
				placeholders.add(placeholder);
			} else {
				let r0 = 'try0: {
					argument_types.add(&match JavaParserFacade::get(self.type_solver).get_type(parameter_value, solve_lambdas) {
						Err(e) => break 'try0 Err(e),
						Ok(s) => s,
					});
					break 'try0 Ok(());
				};
				match r0 {
					Err(e) if java::lang::instance_of::<Exception>(e) => {
						break 'try0 Err(self.failure_handler.handle(e, &String::format("Unable to calculate the type of a parameter of a method call. Method call: %s, Parameter: %s", node, parameter_value)));
					},
					Err(_) => (),
					Ok(_) => (),
				}
			}
			i += 1;
		}
	}

	/// Given a method call find out to which method declaration it corresponds.
	pub fn solve(&self, method_call_expr: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr, solve_lambdas: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let argument_types: List = LinkedList::new();
		let placeholders: List = LinkedList::new();
		self.solve_arguments(method_call_expr, &method_call_expr.get_arguments(), solve_lambdas, argument_types, placeholders)?;
		let res: SymbolReference<ResolvedMethodDeclaration> = JavaParserFactory::get_context(method_call_expr, self.type_solver)?.solve_method(&method_call_expr.get_name().get_id(), argument_types, false);
		for placeholder in placeholders {
			placeholder.set_method(res);
		}
		return res;
	}

	/// Given a method reference find out to which method declaration it corresponds.
	pub fn solve(&self, method_reference_expr: &javaparser_core::com::github::javaparser::ast::expr::method_reference_expr::MethodReferenceExpr, solve_lambdas: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		// pass empty argument list to be populated
		let argument_types: List = LinkedList::new();
		return JavaParserFactory::get_context(method_reference_expr, self.type_solver)?.solve_method(&method_reference_expr.get_identifier(), argument_types, false);
	}

	pub fn solve(&self, annotation_expr: &javaparser_core::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let context: Context = JavaParserFactory::get_context(annotation_expr, self.type_solver)?;
		let type_declaration_symbol_reference: SymbolReference<ResolvedTypeDeclaration> = context.solve_type(&annotation_expr.get_name_as_string());
		if type_declaration_symbol_reference.is_solved() {
			let annotation_declaration: ResolvedAnnotationDeclaration = type_declaration_symbol_reference.get_corresponding_declaration() as ResolvedAnnotationDeclaration;
			return javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference::solved(annotation_declaration);
		}
		return javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference::unsolved();
	}

	pub fn solve(&self, field_access_expr: &javaparser_core::com::github::javaparser::ast::expr::field_access_expr::FieldAccessExpr) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return (JavaParserFactory::get_context(field_access_expr, self.type_solver)? as FieldAccessContext).solve_field(&field_access_expr.get_name().get_id())?;
	}

	/// Get the type associated with the node.
	/// <p>
	/// This method was originally intended to get the type of a value: any value has a type.
	/// <p>
	/// For example:
	/// <pre>
	/// int foo(int a) {
	/// return a; // when getType is invoked on "a" it returns the type "int"
	/// }
	/// </pre>
	/// <p>
	/// Now, users started using also of names of types itself, which do not have a type.
	/// <p>
	/// For example:
	/// <pre>
	/// class A {
	/// int foo(int a) {
	/// return A.someStaticField; // when getType is invoked on "A", which represents a class, it returns
	/// // the type "A" itself while it used to throw UnsolvedSymbolException
	/// }
	/// </pre>
	/// <p>
	/// To accommodate this usage and avoid confusion this method return
	/// the type itself when used on the name of type.
	pub fn get_type(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let r0 = 'try0: {
			return match self.get_type(node, true) {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			};
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<UnsolvedSymbolException>(e) => {
				if java::lang::instance_of::<NameExpr>(node) {
					let name_expr: NameExpr = node as NameExpr;
					let type_declaration: SymbolReference<ResolvedTypeDeclaration> = match JavaParserFactory::get_context(node, self.type_solver) {
						Err(e) => break 'try0 Err(e),
						Ok(s) => s,
					}.solve_type(&name_expr.get_name_as_string());
					if type_declaration.is_solved() && java::lang::instance_of::<ResolvedReferenceTypeDeclaration>(type_declaration.get_corresponding_declaration()) {
						let resolved_reference_type_declaration: ResolvedReferenceTypeDeclaration = type_declaration.get_corresponding_declaration() as ResolvedReferenceTypeDeclaration;
						return ReferenceTypeImpl::undetermined_parameters(resolved_reference_type_declaration);
					}
				}
				break 'try0 Err(self.failure_handler.handle(e));
			},
			Err(_) => (),
			Ok(_) => {
				return self.get_type(node, true)?;
			}
		}
	}

	/*
	     * Returns the resolved Type of the {@code Node}. If the node is a method call
	     * expression and the flag activates lambda expression resolution, the type
	     * of the arguments to the expression are looked up beforehand so that the type
	     * resolution is as relevant as possible.
	     */
	pub fn get_type(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node, solve_lambdas: bool) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if solve_lambdas {
			if !node.contains_data(crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::TYPE_WITH_LAMBDAS_RESOLVED) {
				if java::lang::instance_of::<MethodCallExpr>(node) {
					let method_call_expr: MethodCallExpr = node as MethodCallExpr;
					for arg in method_call_expr.get_arguments() {
						if !arg.contains_data(crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::TYPE_WITH_LAMBDAS_RESOLVED) {
							self.get_type(arg, true)?;
						}
					}
				}
				let res: ResolvedType = self.get_type_concrete(node, solve_lambdas)?;
				if res == null {
					return Err(IllegalStateException::new("Resolved type is null for node: " + node));
				}
				node.set_data(crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::TYPE_WITH_LAMBDAS_RESOLVED, res);
				Log::trace("getType on %s  -> %s", || node, || res);
			}
			return node.get_data(crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::TYPE_WITH_LAMBDAS_RESOLVED)?;
		}
		// Try to return a value from the cache of resolved types using lambda expressions
		let res: Optional = node.find_data(crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::TYPE_WITH_LAMBDAS_RESOLVED)?;
		if res.isPresent() {
			return res.get();
		}
		// Or resolves the node type without resolving the lambda expressions
		return node.find_data(crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::TYPE_WITHOUT_LAMBDAS_RESOLVED)?.orElseGet(|| {
			let res_type: ResolvedType = self.get_type_concrete(node, solve_lambdas)?;
			node.set_data(crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::TYPE_WITHOUT_LAMBDAS_RESOLVED, res_type);
			Log::trace("getType on %s (no solveLambdas) -> %s", || node, || res);
			return res_type;
		});
	}

	pub fn to_method_usage(&self, method_reference_expr: &javaparser_core::com::github::javaparser::ast::expr::method_reference_expr::MethodReferenceExpr, param_types: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage {
		// JLS §15.13.1: "A method reference expression consists of a ReferenceType or Primary,
		// followed by :: and a method name."
		// We need to evaluate the scope to determine what we're referencing.
		let scope: Expression = method_reference_expr.get_scope();
		let type_of_scope: ResolvedType = self.get_type(scope)?;
		// JLS §15.13.1: The scope must be a reference type
		if !type_of_scope.is_reference_type() {
			return Err(UnsupportedOperationException::new("Cannot resolve method reference on non-reference type: " + type_of_scope.getClass().getCanonicalName()));
		}
		// Extract the type declaration from the reference type
		let resolved_type_decl: ResolvedReferenceTypeDeclaration = type_of_scope.as_reference_type()?.get_type_declaration().orElseThrow(|| UnsolvedSymbolException::new("TypeDeclaration unexpectedly empty for type: " + type_of_scope));
		let all_methods: Set = resolved_type_decl.get_all_methods();
		let method_name: String = method_reference_expr.get_identifier();
		// JLS §15.12.2.1: "Identify Potentially Applicable Methods"
		// "The class or interface determined by compile-time step 1 (§15.12.1) is searched
		// for all member methods that are potentially applicable to this method invocation."
		// Filter methods by name first.
		let candidate_methods: List = all_methods.stream().filter(|m| m.get_name().equals(method_name)).collect(&Collectors::toList());
		if candidate_methods.isEmpty() {
			return Err(UnsolvedSymbolException::new("Cannot find method '" + method_name + "' in type " + type_of_scope));
		}
		// JLS §15.13.1: Method references have different forms based on their scope:
		//
		// Form 1: ReferenceType :: [TypeArguments] Identifier
		//   Example: String::length, Integer::parseInt
		//   Two possible interpretations:
		//   a) Static method: All function type parameters map to method parameters
		//      Example: Integer::parseInt with Function<String,Integer>
		//               → parseInt(String) is static, paramTypes = [String]
		//               → ALL paramTypes go to method parameters: [String]
		//
		//   b) Unbound instance method: First function type parameter is the receiver type
		//      Example: String::length with Function<String,Integer>
		//               → length() is instance, paramTypes = [String] where String is receiver
		//               → ONLY remaining paramTypes go to method parameters: []
		//
		// Form 2: Primary :: [TypeArguments] Identifier
		//   Example: foo::convert where foo is an expression
		//   Only instance methods (bound to the Primary expression result)
		//   ALL function type parameters map to method parameters
		//   Example: foo::convert with Function<Integer,String>
		//            → convert(int) is instance, paramTypes = [Integer]
		//            → ALL paramTypes go to method parameters: [Integer]
		//            → The receiver is foo (already bound at reference creation time)
		let mut result: Optional;
		if scope.is_type_expr() && type_of_scope.is_reference_type() && !method_reference_expr.is_scope_primary_expr() {
			// JLS §15.13.1: "If the method reference expression has the form ReferenceType ::
			// [TypeArguments] Identifier, the potentially applicable methods are:"
			//
			// This is FORM 1: The scope is a type name (e.g., String, Integer, Foo)
			//
			// Two distinct cases must be tried:
			// Case 1a: Static method - all paramTypes are method parameters
			// Case 1b: Unbound instance method - first paramType is receiver, rest are method parameters
			// CASE 1a: Try static methods first
			// JLS §15.13.1: For static methods, "the arity of m is k, and the type of each
			// parameter matches the corresponding parameter type of the function type"
			// This means: ALL paramTypes map to method parameters
			let static_methods: List = candidate_methods.stream().filter(|m| m.get_declaration().is_static()).collect(&Collectors::toList());
			if !static_methods.isEmpty() {
				// JLS §15.12.2: Apply the method resolution process (phases 1-3)
				// Pass ALL paramTypes because they all map to method parameters
				result = MethodResolutionLogic::find_most_applicable_usage(static_methods, method_name, param_types, self.type_solver)?;
				if result.isPresent() {
					return result.get();
				}
			}
			// This means: First paramType is the receiver type, remaining paramTypes are method parameters
			if !param_types.isEmpty() {
				let instance_methods: List = candidate_methods.stream().filter(|m| !m.get_declaration().is_static()).collect(&Collectors::toList());
				if !instance_methods.isEmpty() {
					// Split paramTypes: first is receiver, rest are method parameters
					// Example: Function<String, Integer> has paramTypes = [String, Integer]
					//          For String::concat, first param (String) is receiver
					//          Remaining params ([Integer]) go to method parameters
					let method_params: List = param_types.subList(1, &param_types.size());
					// JLS §15.12.2.2-4: Apply phases 1-3 of method resolution
					// Pass only the method parameters (excluding receiver type)
					result = MethodResolutionLogic::find_most_applicable_usage(instance_methods, method_name, method_params, self.type_solver)?;
					if result.isPresent() {
						return result.get();
					}
				}
			}
		} else {
			// JLS §15.13.1: "If the method reference expression has the form
			// Primary :: [TypeArguments] Identifier"
			//
			// This is FORM 2: The scope is an expression (e.g., foo, myString, System.out)
			//
			// CRITICAL: In this form, the expression is evaluated and becomes the BOUND RECEIVER
			// at method reference creation time, not at invocation time.
			//
			// "The potentially applicable methods are the member methods of the type
			// of the Primary that are not static"
			//
			// For bound instance methods: ALL functional interface parameters map to method parameters
			// The receiver is NOT part of paramTypes - it's already bound to the expression result
			//
			// Example from failing test:
			//   Foo foo = new Foo();
			//   Optional<Integer> priority = Optional.of(4);
			//   priority.map(foo::convert).orElse("0");
			//
			// Analysis:
			//   - scope = foo (a Primary expression, not a type)
			//   - foo is evaluated → becomes bound receiver
			//   - map() expects Function<Integer, String>
			//   - paramTypes = [Integer] (from Function's parameter type)
			//   - convert(int) signature: takes 1 parameter
			//   - ALL paramTypes [Integer] go to method parameters
			//   - Match: convert(int) with [Integer] ✓
			let instance_methods: List = candidate_methods.stream().filter(|m| !m.get_declaration().is_static()).collect(&Collectors::toList());
			if instance_methods.isEmpty() {
				return Err(UnsolvedSymbolException::new("No non-static methods named '" + method_name + "' found in type " + type_of_scope + " (method reference with expression scope must reference instance methods)"));
			}
			// JLS §15.12.2.2-4: Apply the three-phase method resolution
			// IMPORTANT: Pass ALL paramTypes - they ALL go to method parameters
			// The receiver (foo) is already bound and is NOT part of paramTypes
			result = MethodResolutionLogic::find_most_applicable_usage(instance_methods, method_name, param_types, self.type_solver)?;
			if result.isPresent() {
				return result.get();
			}
		}
		// If we cannot find a most specific method, the reference is ambiguous or no applicable method exists
		return Err(UnsupportedOperationException::new("Unable to resolve method reference " + method_reference_expr + " with param types " + param_types + ". Candidates found: " + candidate_methods.size() + " method(s) named '" + method_name + "' in type " + type_of_scope));
	}

	fn get_binary_type_concrete(&self, left: &javaparser_core::com::github::javaparser::ast::node::Node, right: &javaparser_core::com::github::javaparser::ast::node::Node, solve_lambdas: bool, operator: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let left_type: ResolvedType = self.get_type_concrete(left, solve_lambdas)?;
		let right_type: ResolvedType = self.get_type_concrete(right, solve_lambdas)?;
		if operator == javaparser_core::com::github::javaparser::ast::expr::binary_expr::Operator::Plus {
			let is_left_string: bool = left_type.is_reference_type() && left_type.as_reference_type()?.get_qualified_name().equals(crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JAVA_LANG_STRING);
			let is_right_string: bool = right_type.is_reference_type() && right_type.as_reference_type()?.get_qualified_name().equals(crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JAVA_LANG_STRING);
			if is_left_string || is_right_string {
				return if is_left_string { left_type } else { right_type };
			}
		}
		// JLS 5.6.2. Binary Numeric Promotion
		//
		// Widening primitive conversion (§5.1.2) is applied to convert either or both operands as specified by the
		// following rules:
		//
		// * If either operand is of type double, the other is converted to double.
		// * Otherwise, if either operand is of type float, the other is converted to float.
		// * Otherwise, if either operand is of type long, the other is converted to long.
		// * Otherwise, both operands are converted to type int.
		let is_left_numeric: bool = left_type.is_primitive() && left_type.as_primitive()?.is_numeric();
		let is_right_numeric: bool = right_type.is_primitive() && right_type.as_primitive()?.is_numeric();
		if is_left_numeric && is_right_numeric {
			return left_type.as_primitive()?.bnp(&right_type.as_primitive()?);
		}
		if right_type.is_assignable_by(left_type) {
			return right_type;
		}
		return left_type;
	}

	/// Should return more like a TypeApplication: a TypeDeclaration and possible typeParametersValues or array
	/// modifiers.
	fn get_type_concrete(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node, solve_lambdas: bool) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if node == null {
			return Err(IllegalArgumentException::new());
		}
		return node.accept(self.type_extractor, solve_lambdas);
	}

	/// Where a node has an interface/class/enum declaration as its ancestor, return the nearest one.
	/// <p>
	/// NOTE: See {@link #findContainingTypeDeclOrObjectCreationExpr} if wanting to include anonymous inner classes.
	/// <p>
	/// For example, these all return X:
	/// {@code public interface X { ... node here ... }}
	/// {@code public class X { ... node here ... }}
	/// {@code public enum X { ... node here ... }}
	/// @param node The Node whose ancestors will be traversed,
	/// @return The first class/interface/enum declaration in the Node's ancestry.
	fn find_containing_type_decl(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::ast::body::type_declaration::TypeDeclaration {
		let mut parent: Node = node;
		while true {
			parent = javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(parent);
			if java::lang::instance_of::<TypeDeclaration>(parent) {
				return parent as TypeDeclaration<?>;
			}
		}
	}

	/// Where a node has an interface/class/enum declaration -- or an object creation expression (anonymous inner class)
	/// -- as its ancestor, return the nearest one.
	/// <p>
	/// NOTE: See {@link #findContainingTypeDecl} if wanting to not include anonymous inner classes.
	/// <p>
	/// For example, these all return X:
	/// <ul>
	/// <li>{@code public interface X { ... node here ... }}</li>
	/// <li>{@code public class X { ... node here ... }}</li>
	/// <li>{@code public enum X { ... node here ... }}</li>
	/// <li><pre>{@code
	/// new ActionListener() {
	/// ... node here ...
	/// public void actionPerformed(ActionEvent e) {
	/// ... or node here ...
	/// }
	/// }
	/// }</pre></li>
	/// </ul>
	/// <p>
	/// @param node The Node whose ancestors will be traversed,
	/// @return The first class/interface/enum declaration -- or object creation expression (anonymous inner class) -- in
	/// the Node's ancestry.
	fn find_containing_type_decl_or_object_creation_expr(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::ast::node::Node {
		let mut parent: Node = node;
		let mut detach_flag: bool = false;
		while true {
			parent = javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(parent);
			if java::lang::instance_of::<BodyDeclaration>(parent) {
				if java::lang::instance_of::<TypeDeclaration>(parent) {
					return parent;
				}
				detach_flag = true;
			}
			if java::lang::instance_of::<ObjectCreationExpr>(parent) {
				if detach_flag {
					return parent;
				}
			}
		}
	}

	/// Where a node has an interface/class/enum declaration -- or an object creation expression in an inner class
	/// references an outer class -- as its ancestor, return the declaration corresponding to the class name specified.
	fn find_containing_type_decl_or_object_creation_expr(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node, class_name: &java::lang::String) -> javaparser_core::com::github::javaparser::ast::node::Node {
		let mut parent: Node = node;
		let mut detach_flag: bool = false;
		while true {
			parent = javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(parent);
			if java::lang::instance_of::<BodyDeclaration>(parent) {
				if java::lang::instance_of::<TypeDeclaration>(parent) && (parent as TypeDeclaration<?>).get_fully_qualified_name().orElse("").endsWith(class_name) {
					return parent;
				}
				detach_flag = true;
			}
			if java::lang::instance_of::<ObjectCreationExpr>(parent) && (parent as ObjectCreationExpr).get_type().get_name().as_string().equals(class_name) {
				if detach_flag {
					return parent;
				}
			}
		}
	}

	/// Convert a {@link Type} into the corresponding {@link ResolvedType}.
	/// @param type      The type to be converted.
	/// @param context   The current context.
	/// @return The type resolved.
	fn convert_to_usage(&self, r#type: &javaparser_core::com::github::javaparser::ast::r#type::r#type::Type, context: &javaparser_core::com::github::javaparser::resolution::context::Context) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if context == null {
			return Err(NullPointerException::new("Context should not be null"));
		}
		return r#type.convert_to_usage(context);
	}

	/// Convert a {@link Type} into the corresponding {@link ResolvedType}.
	/// @param type The type to be converted.
	/// @return The type resolved.
	pub fn convert_to_usage(&self, r#type: &javaparser_core::com::github::javaparser::ast::r#type::r#type::Type) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return self.convert_to_usage(r#type, &JavaParserFactory::get_context(r#type, self.type_solver)?)?;
	}

	fn for_each_stmt_with_variable_declarator(&self, variable_declarator: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) -> java::util::Optional {
		let mut node: Optional = variable_declarator.get_parent_node();
		if !node.isPresent() || !(java::lang::instance_of::<VariableDeclarationExpr>(node.get())) {
			return Optional::empty();
		}
		node = node.get().get_parent_node();
		if !node.isPresent() || !(java::lang::instance_of::<ForEachStmt>(node.get())) {
			return Optional::empty();
		}
		return Optional::of(node.get() as ForEachStmt);
	}

	pub fn convert(&self, r#type: &javaparser_core::com::github::javaparser::ast::r#type::r#type::Type, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return self.convert(r#type, &JavaParserFactory::get_context(node, self.type_solver)?);
	}

	pub fn convert(&self, r#type: &javaparser_core::com::github::javaparser::ast::r#type::r#type::Type, context: &javaparser_core::com::github::javaparser::resolution::context::Context) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return self.convert_to_usage(r#type, context)?;
	}

	pub fn solve_method_as_usage(&self, call: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage {
		let params: List = ArrayList::new();
		if call.get_arguments() != null {
			for param in call.get_arguments() {
				// getTypeConcrete(Node node, boolean solveLambdas)
				let r0 = 'try0: {
					params.add(&match self.get_type(param, false) {
						Err(e) => break 'try0 Err(e),
						Ok(s) => s,
					});
					break 'try0 Ok(());
				};
				match r0 {
					Err(e) if java::lang::instance_of::<Exception>(e) => {
						break 'try0 Err(self.failure_handler.handle(e, &String::format("Error calculating the type of parameter %s of method call %s", param, call)));
					},
					Err(_) => (),
					Ok(_) => (),
				}
			// params.add(getTypeConcrete(param, false));
			}
		}
		let context: Context = JavaParserFactory::get_context(call, self.type_solver)?;
		let method_usage: Optional = context.solve_method_as_usage(&call.get_name().get_id(), params);
		if !method_usage.isPresent() {
			return Err(UnsolvedSymbolException::new("Method '" + call.get_name() + "' cannot be resolved in context " + call + " (line: " + call.get_range().map(|r| "" + r.begin.line).orElse("??") + ") " + context + ". Parameter types: " + params));
		}
		return method_usage.get();
	}

	pub fn get_type_declaration(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		if java::lang::instance_of::<TypeDeclaration>(node) {
			return self.get_type_declaration(node as TypeDeclaration);
		}
		if java::lang::instance_of::<ObjectCreationExpr>(node) {
			return JavaParserAnonymousClassDeclaration::new(node as ObjectCreationExpr, self.type_solver);
		}
		return Err(IllegalArgumentException::new());
	}

	pub fn get_type_declaration(&self, class_or_interface_declaration: &javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		return self.symbol_resolver.to_type_declaration(class_or_interface_declaration);
	}

	/// "this" inserted in the given point, which type would have?
	pub fn get_type_of_this_in(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		// TODO consider static methods
		if java::lang::instance_of::<ClassOrInterfaceDeclaration>(node) {
			return ReferenceTypeImpl::new(&self.get_type_declaration(node as ClassOrInterfaceDeclaration));
		}
		if java::lang::instance_of::<RecordDeclaration>(node) {
			return ReferenceTypeImpl::new(&self.get_type_declaration(node as RecordDeclaration));
		}
		if java::lang::instance_of::<EnumDeclaration>(node) {
			let enum_declaration: JavaParserEnumDeclaration = JavaParserEnumDeclaration::new(node as EnumDeclaration, self.type_solver);
			return ReferenceTypeImpl::new(enum_declaration);
		}
		if java::lang::instance_of::<ObjectCreationExpr>(node) && (node as ObjectCreationExpr).get_anonymous_class_body().isPresent() {
			let anonymous_declaration: JavaParserAnonymousClassDeclaration = JavaParserAnonymousClassDeclaration::new(node as ObjectCreationExpr, self.type_solver);
			return ReferenceTypeImpl::new(anonymous_declaration);
		}
		return self.get_type_of_this_in(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node));
	}

	pub fn get_type_declaration(&self, type_declaration: &javaparser_core::com::github::javaparser::ast::body::type_declaration::TypeDeclaration) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		return self.symbol_resolver.to_type_declaration(type_declaration);
	}

	/// Convert a {@link Class} into the corresponding {@link ResolvedType}.
	/// @param clazz The class to be converted.
	/// @return The class resolved.
	/// @deprecated instead consider SymbolSolver.classToResolvedType(Class<?> clazz)
	pub fn class_to_resolved_type(&self, clazz: &java::lang::Class) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let symbol_solver: Solver = SymbolSolver::new(ReflectionTypeSolver::new());
		return symbol_solver.class_to_resolved_type(clazz);
	}
}

static TYPE_WITH_LAMBDAS_RESOLVED: javaparser_core::com::github::javaparser::ast::data_key::DataKey = Anon::new();

static TYPE_WITHOUT_LAMBDAS_RESOLVED: javaparser_core::com::github::javaparser::ast::data_key::DataKey = Anon::new();

static instances: java::util::Map = WeakHashMap::new();

static JAVA_LANG_STRING: java::lang::String = java::lang::class_of::<String>().getCanonicalName();