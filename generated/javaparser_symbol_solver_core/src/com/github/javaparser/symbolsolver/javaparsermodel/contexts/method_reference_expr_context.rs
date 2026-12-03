use javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demandParentNode;
use javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration;
use javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
use javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr;
use javaparser_core::com::github::javaparser::ast::expr::method_reference_expr::MethodReferenceExpr;
use javaparser_core::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr;
use javaparser_core::com::github::javaparser::ast::stmt::return_stmt::ReturnStmt;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_constructor_declaration::ResolvedConstructorDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::logic::functional_interface_logic::FunctionalInterfaceLogic;
use javaparser_core::com::github::javaparser::resolution::logic::inference_context::InferenceContext;
use javaparser_core::com::github::javaparser::resolution::logic::method_resolution_logic::MethodResolutionLogic;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_lambda_constraint_type::ResolvedLambdaConstraintType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use java::util;

pub trait MethodReferenceExprContext: crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::expression_context::ExpressionContext {
	/// ///
	/// /// Constructors
	/// ///
	/// ///
	/// /// Public methods
	/// ///
	fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	/// ///
	/// /// Private methods
	/// ///
	fn infer_argument_types(&self) -> java::util::List;
	fn resolve_lambda_types(&self, lambda_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> java::util::List;
}

pub struct MethodReferenceExprContext {
	base: crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::expression_context::ExpressionContext,
}

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::abstract_java_parser_context::AbstractJavaParserContext for MethodReferenceExprContext {
	/// ///
	/// /// Constructors
	/// ///
	/// ///
	/// /// Public methods
	/// ///
	fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: AbstractJavaParserContext<?> = o as AbstractJavaParserContext<?>;
		return if self.base.base.wrapped_node != null { self.base.base.wrapped_node.equals(that.wrappedNode) } else { that.wrappedNode == null };
	}
	fn hash_code(&self) -> i32 { if self.base.base.wrapped_node == null { 0 } else { self.base.base.wrapped_node.hash_code() } }
	fn get_parent(&self) -> java::util::Optional {
		let parent_node: Node = self.base.base.wrapped_node.get_parent_node().orElse(null);
		// context.
		if java::lang::instance_of::<MethodCallExpr>(parent_node) {
			let parent_call: MethodCallExpr = parent_node as MethodCallExpr;
			let found: bool = parent_call.get_arguments().contains(self.base.base.wrapped_node);
			if found {
				let mut not_method: Node = parent_node;
				while java::lang::instance_of::<MethodCallExpr>(not_method) {
					not_method = javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(not_method);
				}
				return Optional::of(&JavaParserFactory::get_context(not_method, self.base.base.type_solver)?);
			}
		}
		let mut not_method_node: Node = parent_node;
		// a receiver (i.e., outer.new Inner()), as identified by hasScope.
		while java::lang::instance_of::<MethodCallExpr>(not_method_node) || java::lang::instance_of::<FieldAccessExpr>(not_method_node) || (java::lang::instance_of::<ObjectCreationExpr>(not_method_node) && not_method_node.has_scope()) || (not_method_node != null && not_method_node.has_scope() && self.get_scope(not_method_node).equals(self.base.base.wrapped_node)) {
			not_method_node = not_method_node.get_parent_node().orElse(null);
		}
		if not_method_node == null {
			return Optional::empty();
		}
		let parent_context: Context = JavaParserFactory::get_context(not_method_node, self.base.base.type_solver)?;
		return Optional::of(parent_context);
	}
	// before to call this method verify the node has a scope
	fn get_scope(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::ast::node::Node { (node as NodeWithOptionalScope).get_scope().get() as Node }
	fn solve_symbol_in_parent_context(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let optional_parent_context: Optional = self.get_parent()?;
		if !optional_parent_context.isPresent() {
			return SymbolReference::unsolved();
		}
		// First check if there are any pattern expressions available to this node.
		let parent_context: Context = optional_parent_context.get();
		if java::lang::instance_of::<BinaryExprContext>(parent_context) || java::lang::instance_of::<IfStatementContext>(parent_context) || java::lang::instance_of::<SwitchEntryContext>(parent_context) {
			let type_pattern_exprs: List = parent_context.type_pattern_exprs_exposed_to_child(&self.get_wrapped_node());
			let local_resolution_results: List = type_pattern_exprs.stream().filter(|vd| vd.get_name_as_string().equals(name)).collect(&Collectors::toList());
			match local_resolution_results.size() {
				0 => parent_context.solve_symbol(name),
				1 => {
					let type_pattern_expr: TypePatternExpr = local_resolution_results.get(0).as_type_pattern_expr();
					let decl: JavaParserTypePatternDeclaration = JavaParserSymbolDeclaration::pattern_var(type_pattern_expr, self.base.base.type_solver);
					return SymbolReference::solved(decl);
				},
				_ => {
					return Err(IllegalStateException::new("Unexpectedly more than one reference in scope"));
				}
			}
		}
		return parent_context.solve_symbol(name);
	}
	/// ///
	/// /// Protected methods
	/// ///
	fn solve_with_as_value(&self, symbol_declarator: &javaparser_core::com::github::javaparser::resolution::symbol_declarator::SymbolDeclarator, name: &java::lang::String) -> java::util::Optional { symbol_declarator.get_symbol_declarations().stream().filter(|d| d.get_name().equals(name)).map(Value::from).findFirst() }
	fn find_type_declarations(&self, opt_scope: &java::util::Optional) -> java::util::Collection {
		if opt_scope.isPresent() {
			let scope: Expression = opt_scope.get();
			let mut type_of_scope: ResolvedType;
			let r0 = 'try0: {
				type_of_scope = match JavaParserFacade::get(self.base.base.type_solver).get_type(scope) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
				break 'try0 Ok(());
			};
			match r0 {
				Err(e) if java::lang::instance_of::<Exception>(e) => {
					// If the scope corresponds to a type we should treat it differently
					if java::lang::instance_of::<FieldAccessExpr>(scope) {
						let scope_name: FieldAccessExpr = scope as FieldAccessExpr;
						if self.solve_type(&match scope_name.to_string() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						}).is_solved() {
							return Collections::emptyList();
						}
					}
					break 'try0 Err(UnsolvedSymbolException::new(&scope.to_string()?, &self.base.base.wrapped_node.to_string()?, e));
				},
				Err(_) => (),
				Ok(_) => (),
			}
			if type_of_scope.is_wildcard() {
				if type_of_scope.as_wildcard()?.is_extends() || type_of_scope.as_wildcard()?.is_super() {
					// TODO: Figure out if it is appropriate to remove the orElseThrow() -- if so, how...
					return java::util::Collections::singletonList(&type_of_scope.as_wildcard()?.get_bounded_type()?.as_reference_type()?.get_type_declaration().orElseThrow(|| RuntimeException::new("TypeDeclaration unexpectedly empty.")));
				}
				return java::util::Collections::singletonList(&self.base.base.type_solver.get_solved_java_lang_object()?);
			}
			if type_of_scope.is_array() {
				// method call on array are Object methods
				return java::util::Collections::singletonList(&self.base.base.type_solver.get_solved_java_lang_object()?);
			}
			if type_of_scope.is_type_variable() {
				let result: Collection = ArrayList::new();
				for bound in type_of_scope.as_type_parameter()?.get_bounds() {
					// TODO: Figure out if it is appropriate to remove the orElseThrow() -- if so, how...
					result.add(&bound.get_type().as_reference_type()?.get_type_declaration().orElseThrow(|| RuntimeException::new("TypeDeclaration unexpectedly empty.")));
				}
				return result;
			}
			if type_of_scope.is_constraint() {
				// A ResolvedLambdaConstraintType wraps the inferred bound of an implicit lambda
				// parameter, e.g. when resolving `a` in `Comparator.comparing(a -> a.getName())`.
				// We need the type declaration of the bound so that method lookups (like getName())
				// can proceed.
				// TODO: Figure out if it is appropriate to remove the orElseThrow() -- if so, how...
				let r#type: ResolvedType = type_of_scope.as_constraint_type()?.get_bound();
				if r#type.is_reference_type() {
					// Common case: the bound is a fully-resolved reference type, e.g. `A`.
					return java::util::Collections::singletonList(&r#type.as_reference_type()?.get_type_declaration().orElseThrow(|| RuntimeException::new("TypeDeclaration unexpectedly empty.")));
				}
				if r#type.is_type_variable() {
					// The bound is still an unresolved type variable (e.g. `T` in
					// `Comparator.comparing` when no outer context inference was possible).
					// The best we can do is use the type variable's explicit upper bounds;
					// if the variable is unconstrained (declared as plain `T`), we fall back
					// to Object, which is Java's implicit upper bound for all type parameters.
					let result: Collection = ArrayList::new();
					for bound in r#type.as_type_parameter()?.get_bounds() {
						result.add(&bound.get_type().as_reference_type()?.get_type_declaration().orElseThrow(|| RuntimeException::new("TypeDeclaration unexpectedly empty.")));
					}
					if result.isEmpty() {
						result.add(&self.base.base.type_solver.get_solved_java_lang_object()?);
					}
					return result;
				}
				if r#type.is_wildcard() && r#type.as_wildcard()?.is_super() {
					// The bound is a `? super X` wildcard. This shape arises when
					// LambdaExprContext infers the type of a lambda parameter by matching
					// the outer call's expected parameter type against the inner static
					// method's return type. For example:
					//   stream.sorted(Comparator.comparing(a -> a.getName()))
					// The inference learns that comparing's Comparator<T> must be a
					// Comparator<? super A> (sorted's formal type), so T is registered as
					// `? super A`. The constraint bound here is therefore `? super A`, and
					// we need A's type declaration to look up `getName()`.
					let bounded: ResolvedType = r#type.as_wildcard()?.get_bounded_type()?;
					if bounded.is_reference_type() {
						// Normal case: `? super A` where A is a concrete reference type.
						return java::util::Collections::singletonList(&bounded.as_reference_type()?.get_type_declaration().orElseThrow(|| RuntimeException::new("TypeDeclaration unexpectedly empty.")));
					}
					if bounded.is_type_variable() {
						// Edge case: `? super T` where T is itself still an unresolved type
						// variable (outer context inference did not fully concretize T).
						// Apply the same upper-bound / Object fallback as the plain
						// type-variable case above.
						let result: Collection = ArrayList::new();
						for bound in bounded.as_type_parameter()?.get_bounds() {
							result.add(&bound.get_type().as_reference_type()?.get_type_declaration().orElseThrow(|| RuntimeException::new("TypeDeclaration unexpectedly empty.")));
						}
						if result.isEmpty() {
							result.add(&self.base.base.type_solver.get_solved_java_lang_object()?);
						}
						return result;
					}
				}
				return Err(UnsupportedOperationException::new("The type declaration cannot be found on constraint " + r#type.describe()));
			}
			if type_of_scope.is_union_type() {
				return type_of_scope.as_union_type()?.get_common_ancestor().flatMap(ResolvedReferenceType::getTypeDeclaration).map(Collections::singletonList).orElseThrow(|| UnsolvedSymbolException::new("No common ancestor available for UnionType" + type_of_scope.describe()));
			}
			// TODO: Figure out if it is appropriate to remove the orElseThrow() -- if so, how...
			return java::util::Collections::singletonList(&type_of_scope.as_reference_type()?.get_type_declaration().orElseThrow(|| RuntimeException::new("TypeDeclaration unexpectedly empty.")));
		}
		let mut type_of_scope: ResolvedType = JavaParserFacade::get(self.base.base.type_solver).get_type_of_this_in(self.base.base.wrapped_node);
		// TODO: Figure out if it is appropriate to remove the orElseThrow() -- if so, how...
		return java::util::Collections::singletonList(&type_of_scope.as_reference_type()?.get_type_declaration().orElseThrow(|| RuntimeException::new("TypeDeclaration unexpectedly empty.")));
	}
	/// Similar to solveMethod but we return a MethodUsage.
	/// A MethodUsage corresponds to a MethodDeclaration plus the resolved type variables.
	fn solve_method_as_usage(&self, name: &java::lang::String, arguments_types: &java::util::List) -> java::util::Optional {
		let method_solved: SymbolReference<ResolvedMethodDeclaration> = self.solve_method(name, arguments_types, false);
		if method_solved.is_solved() {
			let method_declaration: ResolvedMethodDeclaration = method_solved.get_corresponding_declaration();
			if !(java::lang::instance_of::<TypeVariableResolutionCapability>(method_declaration)) {
				return Err(UnsupportedOperationException::new(&String::format("Resolved method declarations must implement %s.", &java::lang::class_of::<TypeVariableResolutionCapability>().getName())));
			}
			let method_usage: MethodUsage = (method_declaration as TypeVariableResolutionCapability).resolve_type_variables(self, arguments_types);
			return Optional::of(method_usage);
		}
		return Optional::empty();
	}
	fn get_wrapped_node(&self) -> N { self.base.base.wrapped_node }
	/// When looking for a variable declaration in a pattern expression, there are 2 cases:
	/// 1. The pattern expression is a type pattern expression (e.g. {@code Foo f}), in which case we can just compare
	/// the name of the variable we're trying to resolve with the name declared in the pattern.
	/// 2. The pattern expression is a record pattern expression (e.g. {@code Foo (Bar b, Baz (...) )}), in which case
	/// we need to traverse the "pattern tree" to find all type pattern expressions, so that we can compare names
	/// for all of these.
	/// In both cases, we only really care about the type pattern expressions, so this method simply does a traversal
	/// of the pattern tree to find all type pattern expressions contained in it.
	/// @param patternExpr the root of the pattern tree to traverse
	/// @return all type pattern expressions discovered in the tree
	fn type_pattern_exprs_discovered_in_pattern(&self, pattern_expr: &javaparser_core::com::github::javaparser::ast::expr::component_pattern_expr::ComponentPatternExpr) -> java::util::List {
		let discovered_type_patterns: List = ArrayList::new();
		let patterns_to_check: Queue = ArrayDeque::new();
		patterns_to_check.add(pattern_expr);
		while !patterns_to_check.isEmpty() {
			let pattern_to_check: ComponentPatternExpr = patterns_to_check.remove();
			if pattern_to_check.is_type_pattern_expr() {
				if !pattern_to_check.as_type_pattern_expr()?.get_name_as_string().equals(javaparser_core::com::github::javaparser::ast::expr::match_all_pattern_expr::MatchAllPatternExpr::UNNAMED_PLACEHOLDER) {
					discovered_type_patterns.add(&pattern_to_check.as_type_pattern_expr()?);
				}
			} else if pattern_to_check.is_record_pattern_expr() {
				patterns_to_check.addAll(&pattern_to_check.as_record_pattern_expr()?.get_pattern_list());
			} else if !pattern_to_check.is_match_all_pattern_expr() {
				return Err(UnsupportedOperationException::new(&String::format("Discovering type pattern expressions in %s not supported", &pattern_expr.getClass().getName())));
			}
		}
		return discovered_type_patterns;
	}
	fn find_exposed_pattern_in_parent_context(&self, parent: &javaparser_core::com::github::javaparser::ast::node::Node, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let context: Context = JavaParserFactory::get_context(parent, self.base.base.type_solver)?;
		let pattern_variables_exposed_to_wrapped_node: List = context.type_pattern_exprs_exposed_to_child(self.base.base.wrapped_node);
		for type_pattern_expr in pattern_variables_exposed_to_wrapped_node {
			if type_pattern_expr.get_name_as_string().equals(name) {
				return SymbolReference::solved(&JavaParserSymbolDeclaration::pattern_var(type_pattern_expr, self.base.base.type_solver));
			}
		}
		return SymbolReference::unsolved();
	}
	fn type_pattern_exprs_exposed_from_children(&self) -> java::util::List {
		let variable_visitor: PatternVariableVisitor = PatternVariableVisitor::new();
		return self.base.base.wrapped_node.accept(variable_visitor, null).get_variables_introduced_if_true();
	}
	fn negated_type_pattern_exprs_exposed_from_children(&self) -> java::util::List {
		let variable_visitor: PatternVariableVisitor = PatternVariableVisitor::new();
		return self.base.base.wrapped_node.accept(variable_visitor, null).get_variables_introduced_if_false();
	}
}

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::expression_context::ExpressionContext for MethodReferenceExprContext {
	fn solve_symbol_as_value(&self, name: &java::lang::String) -> java::util::Optional {
		let solved_symbol: SymbolReference<? extends ResolvedValueDeclaration> = self.solve_symbol(name)?;
		return solved_symbol.get_declaration().map(Value::from);
	}
	fn solve_symbol(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let maybe_parent: Optional = self.get_parent()?.map(Context::getWrappedNode);
		if maybe_parent.isPresent() {
			let symbol_from_pattern: SymbolReference<? extends ResolvedValueDeclaration> = self.find_exposed_pattern_in_parent_context(&maybe_parent.get(), name)?;
			if symbol_from_pattern.is_solved() {
				return symbol_from_pattern;
			}
		}
		return self.solve_symbol_in_parent_context(name)?;
	}
}

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::method_reference_expr_context::MethodReferenceExprContext for MethodReferenceExprContext {
	/// ///
	/// /// Constructors
	/// ///
	/// ///
	/// /// Public methods
	/// ///
	fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		if "new".equals(name) {
			return Err(UnsupportedOperationException::new("Constructor calls not yet resolvable"));
		}
		arguments_types.addAll(&self.infer_argument_types()?);
		let mut rrtds: Collection = self.find_type_declarations(&Optional::of(&self.base.base.wrapped_node.get_scope()))?;
		if rrtds.isEmpty() {
			// if the bounds of a type parameter are empty, then the bound is implicitly "extends Object"
			// we don't make this _ex_plicit in the data representation because that would affect codegen
			// and make everything generate like <T extends Object> instead of <T>
			// https://github.com/javaparser/javaparser/issues/2044
			rrtds = Collections::singleton(&self.base.base.type_solver.get_solved_java_lang_object()?);
		}
		for rrtd in rrtds {
			let first_res_attempt: SymbolReference<ResolvedMethodDeclaration> = MethodResolutionLogic::solve_method_in_type(rrtd, name, arguments_types, false)?;
			if first_res_attempt.is_solved() {
				return first_res_attempt;
			}
			let second_res_attempt: SymbolReference<ResolvedMethodDeclaration> = MethodResolutionLogic::solve_method_in_type(rrtd, name, &Collections::emptyList(), false)?;
			if second_res_attempt.is_solved() {
				return second_res_attempt;
			}
		}
		return SymbolReference::unsolved();
	}
	/// ///
	/// /// Private methods
	/// ///
	fn infer_argument_types(&self) -> java::util::List {
		if java::lang::instance_of::<MethodCallExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(self.base.base.wrapped_node)) {
			let method_call_expr: MethodCallExpr = javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(self.base.base.wrapped_node) as MethodCallExpr;
			let method_usage: MethodUsage = JavaParserFacade::get(self.base.base.type_solver).solve_method_as_usage(method_call_expr)?;
			let pos: i32 = method_call_expr.get_argument_position(self.base.base.wrapped_node)?;
			let rmd: ResolvedMethodDeclaration = method_usage.get_declaration();
			// Since variable parameters are represented by an array, in case we deal with
			// the variadic parameter we have to take into account the base type of the
			// array.
			let lambda_type: ResolvedType = if (rmd.has_variadic_parameter() && pos >= rmd.get_number_of_params() - 1) { rmd.get_last_param()?.get_type().as_array_type()?.get_component_type() } else { method_usage.get_param_type(pos) };
			return self.resolve_lambda_types(lambda_type)?;
		}
		if java::lang::instance_of::<ObjectCreationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(self.base.base.wrapped_node)) {
			let object_creation_expr: ObjectCreationExpr = javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(self.base.base.wrapped_node) as ObjectCreationExpr;
			let rcd: ResolvedConstructorDeclaration = JavaParserFacade::get(self.base.base.type_solver).solve(object_creation_expr).get_corresponding_declaration();
			let pos: i32 = object_creation_expr.get_argument_position(self.base.base.wrapped_node)?;
			// Since variable parameters are represented by an array, in case we deal with
			// the variadic parameter we have to take into account the base type of the
			// array.
			let lambda_type: ResolvedType = if (rcd.has_variadic_parameter() && pos >= rcd.get_number_of_params() - 1) { rcd.get_last_param()?.get_type().as_array_type()?.get_component_type() } else { rcd.get_param(pos).get_type() };
			return self.resolve_lambda_types(lambda_type)?;
		}
		if java::lang::instance_of::<VariableDeclarator>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(self.base.base.wrapped_node)) {
			let variable_declarator: VariableDeclarator = javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(self.base.base.wrapped_node) as VariableDeclarator;
			let t: ResolvedType = JavaParserFacade::get(self.base.base.type_solver).convert_to_usage(&variable_declarator.get_type());
			let functional_method: Optional = FunctionalInterfaceLogic::get_functional_method(t);
			if functional_method.isPresent() {
				let resolved_types: List = ArrayList::new();
				for lambda_type in functional_method.get().get_param_types() {
					// Replace parameter from declarator
					let inferred_types: Map = HashMap::new();
					if lambda_type.is_reference_type() {
						for entry in lambda_type.as_reference_type()?.get_type_parameters_map() {
							if entry.b.is_type_variable() && entry.b.as_type_parameter()?.declared_on_type() {
								let ot: ResolvedType = t.as_reference_type()?.type_parameters_map().get_value(entry.a);
								lambda_type = lambda_type.replace_type_variables(entry.a, ot, inferred_types);
							}
						}
					} else if lambda_type.is_type_variable() && lambda_type.as_type_parameter()?.declared_on_type() {
						lambda_type = t.as_reference_type()?.type_parameters_map().get_value(&lambda_type.as_type_parameter()?);
					}
					resolved_types.add(lambda_type);
				}
				return resolved_types;
			}
			return Err(UnsupportedOperationException::new());
		}
		if java::lang::instance_of::<ReturnStmt>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(self.base.base.wrapped_node)) {
			let return_stmt: ReturnStmt = javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(self.base.base.wrapped_node) as ReturnStmt;
			let opt_declaration: Optional = return_stmt.find_ancestor(java::lang::class_of::<MethodDeclaration>());
			if opt_declaration.isPresent() {
				let t: ResolvedType = JavaParserFacade::get(self.base.base.type_solver).convert_to_usage(&opt_declaration.get().as_method_declaration().get_type());
				let functional_method: Optional = FunctionalInterfaceLogic::get_functional_method(t);
				if functional_method.isPresent() {
					let resolved_types: List = ArrayList::new();
					for lambda_type in functional_method.get().get_param_types() {
						// Replace parameter from declarator
						let inferred_types: Map = HashMap::new();
						if lambda_type.is_reference_type() {
							for entry in lambda_type.as_reference_type()?.get_type_parameters_map() {
								if entry.b.is_type_variable() && entry.b.as_type_parameter()?.declared_on_type() {
									let ot: ResolvedType = t.as_reference_type()?.type_parameters_map().get_value(entry.a);
									lambda_type = lambda_type.replace_type_variables(entry.a, ot, inferred_types);
								}
							}
						} else if lambda_type.is_type_variable() && lambda_type.as_type_parameter()?.declared_on_type() {
							lambda_type = t.as_reference_type()?.type_parameters_map().get_value(&lambda_type.as_type_parameter()?);
						}
						resolved_types.add(lambda_type);
					}
					return resolved_types;
				}
				return Err(UnsupportedOperationException::new());
			}
			return Err(UnsupportedOperationException::new());
		}
		return Err(UnsupportedOperationException::new());
	}
	fn resolve_lambda_types(&self, lambda_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> java::util::List {
		// Get the functional method in order for us to resolve it's type arguments properly
		let functional_method_opt: Optional = FunctionalInterfaceLogic::get_functional_method(lambda_type);
		if functional_method_opt.isPresent() {
			let functional_method: MethodUsage = functional_method_opt.get();
			let resolved_types: List = ArrayList::new();
			for r#type in functional_method.get_param_types() {
				let inference_context: InferenceContext = InferenceContext::new(self.base.base.type_solver);
				// Resolve each type variable of the lambda, and use this later to infer the type of each
				// implicit parameter
				inference_context.add_pair(ReferenceTypeImpl::new(&functional_method.declaring_type()), lambda_type)?;
				// Now resolve the argument type using the inference context
				let arg_type: ResolvedType = inference_context.resolve(&inference_context.add_single(r#type)?)?;
				let mut con_type: ResolvedLambdaConstraintType;
				if arg_type.is_wildcard() {
					con_type = ResolvedLambdaConstraintType::bound(&arg_type.as_wildcard()?.get_bounded_type()?);
				} else {
					con_type = ResolvedLambdaConstraintType::bound(arg_type);
				}
				resolved_types.add(con_type);
			}
			return resolved_types;
		}
		return Err(UnsupportedOperationException::new());
	}
}

impl MethodReferenceExprContext {
	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::expr::method_reference_expr::MethodReferenceExpr, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::method_reference_expr_context::MethodReferenceExprContext {
		let mut self_ = MethodReferenceExprContext {
			base: ExpressionContext::new(wrapped_node, type_solver),
		};
		self_
	}
}

impl crate::com::github::javaparser::resolution::context::Context for MethodReferenceExprContext {}