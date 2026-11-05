use javaparser_core::com::github::javaparser::ast::expr::expression::Expression::EXCLUDE_ENCLOSED_EXPR;
use javaparser_core::com::github::javaparser::ast::expr::expression::Expression::IS_NOT_ENCLOSED_EXPR;
use javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demandParentNode;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration;
use javaparser_core::com::github::javaparser::ast::body::parameter::Parameter;
use javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
use javaparser_core::com::github::javaparser::ast::expr::assign_expr::AssignExpr;
use javaparser_core::com::github::javaparser::ast::expr::cast_expr::CastExpr;
use javaparser_core::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr;
use javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr;
use javaparser_core::com::github::javaparser::ast::stmt::return_stmt::ReturnStmt;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::symbol_declarator::SymbolDeclarator;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration;
use javaparser_core::com::github::javaparser::resolution::logic::functional_interface_logic::FunctionalInterfaceLogic;
use javaparser_core::com::github::javaparser::resolution::logic::inference_context::InferenceContext;
use javaparser_core::com::github::javaparser::resolution::logic::method_resolution_logic::MethodResolutionLogic;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::value::Value;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_lambda_constraint_type::ResolvedLambdaConstraintType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_factory::JavaParserFactory;
use java::util;

/// @author Federico Tomassetti
pub trait LambdaExprContext: crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::expression_context::ExpressionContext {
	/*
	     * Infers the type of a parameter of a lambda expression
	     */
	fn solve_lambda_parameter(&self, t: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, parameter_index: i32) -> java::util::Optional;
	fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn parameters_exposed_to_child(&self, child: &javaparser_core::com::github::javaparser::ast::node::Node) -> java::util::List;
}

pub struct LambdaExprContext {
	base: crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::expression_context::ExpressionContext,
}

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::abstract_java_parser_context::AbstractJavaParserContext for LambdaExprContext {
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
	fn solve_with_as_value(&self, symbol_declarator: &javaparser_core::com::github::javaparser::resolution::symbol_declarator::SymbolDeclarator, name: &java::lang::String) -> java::util::Optional {
		for decl in symbol_declarator.get_symbol_declarations() {
			if decl.get_name().equals(name) {
				return Err(UnsupportedOperationException::new("Symbol with name " + name + " already exists in symbol declarator"));
			}
		}
		return Optional::empty();
	}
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

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::expression_context::ExpressionContext for LambdaExprContext {
	fn solve_symbol_as_value(&self, name: &java::lang::String) -> java::util::Optional {
		let mut index: i32 = -1;
		for parameter in self.base.base.wrapped_node.get_parameters() {
			index += 1;
			let sb: SymbolDeclarator = JavaParserFactory::get_symbol_declarator(parameter, self.base.base.type_solver);
			for decl in sb.get_symbol_declarations() {
				if decl.get_name().equals(name) {
					let parent_node: Node = javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(self.base.base.wrapped_node, javaparser_core::com::github::javaparser::ast::expr::expression::IS_NOT_ENCLOSED_EXPR);
					if java::lang::instance_of::<MethodCallExpr>(parent_node) {
						let method_call_expr: MethodCallExpr = parent_node as MethodCallExpr;
						let method_usage: MethodUsage = JavaParserFacade::get(self.base.base.type_solver).solve_method_as_usage(method_call_expr)?;
						let i: i32 = method_call_expr.get_argument_position(self.base.base.wrapped_node, javaparser_core::com::github::javaparser::ast::expr::expression::EXCLUDE_ENCLOSED_EXPR)?;
						let lambda_or_varargs_type: ResolvedType = MethodResolutionLogic::get_method_usage_explicit_and_variadic_parameter_type(method_usage, i);
						let mut lambda_type: ResolvedType;
						// functional method below.
						if lambda_or_varargs_type.is_array() {
							lambda_type = lambda_or_varargs_type.as_array_type()?.get_component_type();
						} else {
							lambda_type = lambda_or_varargs_type;
						}
						// Get the functional method in order for us to resolve it's type arguments properly
						let functional_method_opt: Optional = FunctionalInterfaceLogic::get_functional_method(lambda_type);
						if functional_method_opt.isPresent() {
							let functional_method: MethodUsage = functional_method_opt.get();
							let inference_context: InferenceContext = InferenceContext::new(self.base.base.type_solver);
							// Resolve each type variable of the lambda, and use this later to infer the type of each
							// implicit parameter
							lambda_type.as_reference_type()?.get_type_declaration().ifPresent(|type_declaration| {
								inference_context.add_pair(lambda_type, ReferenceTypeImpl::new(type_declaration))?;
							});
							// fallback) instead of crashing.
							let r0 = 'try0: {
								let outer_node: Node = javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(method_call_expr, javaparser_core::com::github::javaparser::ast::expr::expression::IS_NOT_ENCLOSED_EXPR);
								if java::lang::instance_of::<MethodCallExpr>(outer_node) {
									let outer_call: MethodCallExpr = outer_node as MethodCallExpr;
									// Find the position of methodCallExpr in the outer call's arguments
									// so we can retrieve the corresponding formal parameter type.
									let mut outer_arg_pos: i32 = -1;
									for k in 0..outer_call.get_arguments().size() {
										if outer_call.get_arguments().get(k) == method_call_expr {
											outer_arg_pos = k;
											break;
										}
									}
									// substitute the outer method's type parameters.
									if outer_arg_pos >= 0 && outer_call.has_scope() {
										let outer_scope_type: ResolvedType = match JavaParserFacade::get(self.base.base.type_solver).get_type(&outer_call.get_scope().get()) {
											Err(e) => break 'try0 Err(e),
											Ok(s) => s,
										};
										if outer_scope_type.is_reference_type() {
											let outer_method_name: String = outer_call.get_name_as_string();
											let outer_arg_count: i32 = outer_call.get_arguments().size();
											/* final */ let f_outer_arg_pos: i32 = outer_arg_pos;
											/* final */ let f_outer_scope_type: ResolvedType = outer_scope_type;
											// getTypeDeclaration().getAllMethods() returns MethodUsage objects
											// whose parameter types still carry the type declaration's own
											// type parameters (e.g. Stream<T_stream>), not yet substituted
											// with the concrete arguments (e.g. Stream<A>). We apply
											// useThisTypeParametersOnTheGivenType() below to perform that
											// substitution using the outer scope's concrete type arguments.
											match outer_scope_type.as_reference_type() {
												Err(e) => break 'try0 Err(e),
												Ok(s) => s,
											}.get_type_declaration().ifPresent(|outer_decl| {
												for mu in outer_decl.get_all_methods() {
													if mu.get_name().equals(outer_method_name) && mu.get_no_params() == outer_arg_count {
														// Raw parameter type from the type declaration,
														// e.g. `Comparator<? super T_stream>` for sorted.
														let raw_type: ResolvedType = MethodResolutionLogic::get_method_usage_explicit_and_variadic_parameter_type(mu, f_outer_arg_pos);
														// Substitute the outer scope's concrete type
														// arguments (e.g. T_stream → A for Stream<A>),
														// yielding the expected type `Comparator<? super A>`.
														let expected_type: ResolvedType = match match f_outer_scope_type.as_reference_type() {
															Err(e) => break 'try0 Err(e),
															Ok(s) => s,
														}.use_this_type_parameters_on_the_given_type(raw_type) {
															Err(e) => break 'try0 Err(e),
															Ok(s) => s,
														};
														// Register the pair in the inference context:
														//   comparing's return type `Comparator<T>`
														//   ↔ expected type `Comparator<? super A>`
														// This lets the engine resolve T → `? super A`,
														// whose bound (A) is the concrete element type.
														match inference_context.add_pair(&method_usage.return_type(), expected_type) {
															Err(e) => break 'try0 Err(e),
															Ok(s) => s,
														};
														break;
													}
												}
											});
										}
									}
								}
								break 'try0 Ok(());
							};
							match r0 {
								Err(ignored) if java::lang::instance_of::<Exception>(ignored) => {},
								Err(_) => (),
								Ok(_) => (),
							}
							// Find the position of this lambda argument
							let mut found: bool = false;
							let mut lambda_param_index: i32;
							{
								lambda_param_index = 0;
								while lambda_param_index < self.base.base.wrapped_node.get_parameters().size() {
									if self.base.base.wrapped_node.get_parameter(lambda_param_index).get_name().get_identifier().equals(name) {
										found = true;
										break;
									}
									lambda_param_index += 1;
								}
							}
							if !found {
								return Optional::empty();
							}
							// Now resolve the argument type using the inference context
							let arg_type: ResolvedType = match inference_context.resolve(&match inference_context.add_single(&functional_method.get_param_type(lambda_param_index)) {
								Err(e) => break 'try0 Err(e),
								Ok(s) => s,
							}) {
								Err(e) => break 'try0 Err(e),
								Ok(s) => s,
							};
							let mut con_type: ResolvedLambdaConstraintType;
							if arg_type.is_wildcard() {
								con_type = ResolvedLambdaConstraintType::bound(&match match arg_type.as_wildcard() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								}.get_bounded_type() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								});
							} else {
								con_type = ResolvedLambdaConstraintType::bound(arg_type);
							}
							let value: Value = Value::new(con_type, name);
							return Optional::of(value);
						}
						return Optional::empty();
					}
					if java::lang::instance_of::<VariableDeclarator>(parent_node) {
						let variable_declarator: VariableDeclarator = parent_node as VariableDeclarator;
						let t: ResolvedType = JavaParserFacade::get(self.base.base.type_solver).convert_to_usage(&variable_declarator.get_type());
						return self.solve_lambda_parameter(t, index).map(|resolved_lamdba_type_parametre| Optional::of(Value::new(resolved_lamdba_type_parametre, name))).orElseThrow(|| UnsupportedOperationException::new("functional method is not present in variable declarator"));
					}
					if java::lang::instance_of::<ReturnStmt>(parent_node) {
						let return_stmt: ReturnStmt = parent_node as ReturnStmt;
						let opt_declaration: Optional = return_stmt.find_ancestor(java::lang::class_of::<MethodDeclaration>());
						if opt_declaration.isPresent() {
							let t: ResolvedType = JavaParserFacade::get(self.base.base.type_solver).convert_to_usage(&opt_declaration.get().as_method_declaration().get_type());
							return self.solve_lambda_parameter(t, index).map(|resolved_lamdba_type_parametre| Optional::of(Value::new(resolved_lamdba_type_parametre, name))).orElseThrow(|| UnsupportedOperationException::new("functional method is not present in return expression"));
						}
					}
					if java::lang::instance_of::<CastExpr>(parent_node) {
						let cast_expr: CastExpr = parent_node as CastExpr;
						let t: ResolvedType = JavaParserFacade::get(self.base.base.type_solver).convert_to_usage(&cast_expr.get_type());
						return self.solve_lambda_parameter(t, index).map(|resolved_lamdba_type_parametre| Optional::of(Value::new(resolved_lamdba_type_parametre, name))).orElseThrow(|| UnsupportedOperationException::new("functional method is not present in cast expression"));
					}
					if java::lang::instance_of::<AssignExpr>(parent_node) {
						let expr: AssignExpr = parent_node as AssignExpr;
						let t: ResolvedType = expr.calculate_resolved_type();
						return self.solve_lambda_parameter(t, index).map(|resolved_lamdba_type_parametre| Optional::of(Value::new(resolved_lamdba_type_parametre, name))).orElseThrow(|| UnsupportedOperationException::new("Unknown node type: " + parent_node.getClass().getSimpleName()));
					}
					break 'try0 Err(UnsupportedOperationException::new("Unknown node type: " + parent_node.getClass().getSimpleName()));
				}
			}
		}
		// if nothing is found we should check for patterns and ask the parent context
		return self.base.solve_symbol_as_value(name);
	}
	fn solve_symbol(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		for parameter in self.base.base.wrapped_node.get_parameters() {
			let sb: SymbolDeclarator = JavaParserFactory::get_symbol_declarator(parameter, self.base.base.type_solver);
			let symbol_reference: SymbolReference<ResolvedValueDeclaration> = crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::abstract_java_parser_context::AbstractJavaParserContext::solve_with(sb, name);
			if symbol_reference.is_solved() {
				return symbol_reference;
			}
		}
		// if nothing is found we should check for patterns and ask the parent context
		return self.base.solve_symbol(name)?;
	}
}

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::lambda_expr_context::LambdaExprContext for LambdaExprContext {
	/*
	     * Infers the type of a parameter of a lambda expression
	     */
	fn solve_lambda_parameter(&self, t: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, parameter_index: i32) -> java::util::Optional {
		let mut lambda_type: ResolvedType = null;
		let functional_method: Optional = FunctionalInterfaceLogic::get_functional_method(t);
		if functional_method.isPresent() {
			lambda_type = functional_method.get().get_param_type(parameter_index);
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
		}
		return Optional::ofNullable(lambda_type);
	}
	fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference { self.solve_method_in_parent_context(name, arguments_types, false) }
	fn parameters_exposed_to_child(&self, child: &javaparser_core::com::github::javaparser::ast::node::Node) -> java::util::List {
		// direct child?
		if child == self.base.base.wrapped_node.get_body() {
			return self.base.base.wrapped_node.get_parameters();
		}
		return Collections::emptyList();
	}
}

impl LambdaExprContext {
	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::lambda_expr_context::LambdaExprContext {
		let mut self_ = LambdaExprContext {
			base: ExpressionContext::new(wrapped_node, type_solver),
		};
		self_
	}
}

impl crate::com::github::javaparser::resolution::context::Context for LambdaExprContext {}