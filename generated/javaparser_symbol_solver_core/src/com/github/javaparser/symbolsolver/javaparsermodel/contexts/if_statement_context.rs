use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::expr::expression::Expression;
use javaparser_core::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr;
use javaparser_core::com::github::javaparser::ast::stmt::if_stmt::IfStmt;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::normal_completion_visitor::NormalCompletionVisitor;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_result::PatternVariableResult;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::pattern_variable_visitor::PatternVariableVisitor;
use java::util::Collections;
use java::util::LinkedList;
use java::util::List;

pub trait IfStatementContext: crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::statement_context::StatementContext {
	/// The following rules apply to a statement if (e) S:
	/// - A pattern variable introduced by e when true is definitely matched at S.
	/// The following rules apply to a statement if (e) S else T:
	/// - A pattern variable introduced by e when true is definitely matched at S.
	/// - A pattern variable introduced by e when false is definitely matched at T.
	/// https://docs.oracle.com/javase/specs/jls/se22/html/jls-6.html#jls-6.3.2.2
	fn type_pattern_exprs_exposed_to_child(&self, child: &javaparser_core::com::github::javaparser::ast::node::Node) -> java::util::List;
	/// <pre>{@code
	/// if() {
	/// // Does not match here (doesn't need to, as stuff inside of the if() is likely in context..)
	/// } else if() {
	/// // Matches here
	/// } else {
	/// // Matches here
	/// }
	/// }</pre>
	/// @return true, If this is an if inside of an if...
	fn node_context_is_chained_if_else_if(&self, parent_context: &javaparser_core::com::github::javaparser::resolution::context::Context) -> bool;
	/// <pre>{@code
	/// if() {
	/// // Does not match here (doesn't need to, as stuff inside of the if() is likely in context..)
	/// } else {
	/// // Does not match here, as the else block is a field inside of an ifstmt as opposed to child
	/// }
	/// }</pre>
	/// @return true, If this is an else inside of an if...
	fn node_context_is_immediate_child_else(&self, parent_context: &javaparser_core::com::github::javaparser::resolution::context::Context) -> bool;
	/// <pre>{@code
	/// if() {
	/// // Does not match here (doesn't need to, as stuff inside of the if() is likely in context..)
	/// } else {
	/// // Does not match here, as the else block is a field inside of an ifstmt as opposed to child
	/// }
	/// }</pre>
	/// @return true, If this is an else inside of an if...
	fn node_context_is_then_of_if_stmt(&self, parent_context: &javaparser_core::com::github::javaparser::resolution::context::Context) -> bool;
	fn node_context_is_condition_of_if_stmt(&self, parent_context: &javaparser_core::com::github::javaparser::resolution::context::Context) -> bool;
}

pub struct IfStatementContext {
	base: crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::statement_context::StatementContext,
}

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::abstract_java_parser_context::AbstractJavaParserContext for IfStatementContext {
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
	fn solve_with_as_value(&self, symbol_declarator: &javaparser_core::com::github::javaparser::resolution::symbol_declarator::SymbolDeclarator, name: &java::lang::String) -> java::util::Optional { self.base.solve_with_as_value(symbol_declarator, name) }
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

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::statement_context::StatementContext for IfStatementContext {
	fn solve_symbol_as_value(&self, name: &java::lang::String) -> java::util::Optional {
		// if we're in a multiple Variable declaration line (for ex: double a=0, b=a;)
		let mut symbol_declarator: SymbolDeclarator = JavaParserFactory::get_symbol_declarator(self.base.base.wrapped_node, self.base.base.type_solver)?;
		let mut symbol_reference: Optional = self.solve_with_as_value(symbol_declarator, name);
		if symbol_reference.isPresent() {
			return symbol_reference;
		}
		// If there is no parent
		if !self.get_parent()?.isPresent() {
			return Optional::empty();
		}
		let parent_context: Context = self.get_parent()?.get();
		let optional_parent_node: Optional = self.base.base.wrapped_node.get_parent_node();
		if !optional_parent_node.isPresent() {
			return Optional::empty();
		}
		let parent_of_wrapped_node: Node = optional_parent_node.get();
		if java::lang::instance_of::<MethodDeclaration>(parent_of_wrapped_node) {
			return parent_context.solve_symbol_as_value(name);
		}
		if java::lang::instance_of::<LambdaExpr>(parent_of_wrapped_node) {
			return parent_context.solve_symbol_as_value(name);
		}
		if !(java::lang::instance_of::<NodeWithStatements>(parent_of_wrapped_node)) {
			return parent_context.solve_symbol_as_value(name);
		}
		let node_with_stmt: NodeWithStatements<?> = parent_of_wrapped_node as NodeWithStatements<?>;
		let mut position: i32 = -1;
		// Get the position of the wrapped node.
		for i in 0..node_with_stmt.get_statements().size() {
			if node_with_stmt.get_statements().get(i).equals(self.base.base.wrapped_node) {
				position = i;
			}
		}
		if position == -1 {
			return Err(RuntimeException::new());
		}
		// prior to usage.
		{
			let mut statement_index: i32 = position - 1;
			while statement_index >= 0 {
				let statement: Statement = node_with_stmt.get_statements().get(statement_index);
				symbol_declarator = JavaParserFactory::get_symbol_declarator(statement, self.base.base.type_solver)?;
				symbol_reference = self.solve_with_as_value(symbol_declarator, name);
				if symbol_reference.isPresent() {
					return symbol_reference;
				}
				statement_index -= 1;
			}
		}
		// If nothing is found we should ask the grand parent context.
		return parent_context.get_parent().map(|context| context.solve_symbol_as_value(name)).orElse(&Optional::empty());
	}
	fn solve_symbol(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference { self.solve_symbol(name, true)? }
	fn solve_symbol(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference { self.solve_symbol(name, true)? }
	fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference { self.solve_method_in_parent_context(name, arguments_types, false) }
	/// The following rules apply to a statement if (e) S:
	/// - A pattern variable is introduced by if (e) S iff
	/// (i) it is introduced by e when false and
	/// (ii) S cannot complete normally.
	/// The following rules apply to a statement if (e) S else T:
	/// - A pattern variable is introduced by if (e) S else T iff either:
	/// - It is introduced by e when true, and S can complete normally, and T cannot complete normally; or
	/// - It is introduced by e when false, and S cannot complete normally, and T can complete normally.
	fn get_introduced_type_patterns(&self) -> java::util::List {
		let variable_visitor: PatternVariableVisitor = PatternVariableVisitor::new();
		let condition: Expression = self.base.base.wrapped_node.get_condition();
		let patterns_in_scope: PatternVariableResult = condition.accept(variable_visitor, null);
		let completion_visitor: NormalCompletionVisitor = NormalCompletionVisitor::new();
		let then_can_complete_normally: bool = self.base.base.wrapped_node.get_then_stmt().accept(completion_visitor, null);
		// If there is no else block, then we can treat it as an empty block which can complete normally by definition
		let else_can_complete_normally: bool = !self.base.base.wrapped_node.get_else_stmt().isPresent() || self.base.base.wrapped_node.get_else_stmt().get().accept(completion_visitor, null);
		if then_can_complete_normally && !else_can_complete_normally {
			return patterns_in_scope.get_variables_introduced_if_true();
		}
		if !then_can_complete_normally && else_can_complete_normally {
			return patterns_in_scope.get_variables_introduced_if_false();
		}
		return Collections::emptyList();
	}
}

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::if_statement_context::IfStatementContext for IfStatementContext {
	/// The following rules apply to a statement if (e) S:
	/// - A pattern variable introduced by e when true is definitely matched at S.
	/// The following rules apply to a statement if (e) S else T:
	/// - A pattern variable introduced by e when true is definitely matched at S.
	/// - A pattern variable introduced by e when false is definitely matched at T.
	/// https://docs.oracle.com/javase/specs/jls/se22/html/jls-6.html#jls-6.3.2.2
	fn type_pattern_exprs_exposed_to_child(&self, child: &javaparser_core::com::github::javaparser::ast::node::Node) -> java::util::List {
		let variable_visitor: PatternVariableVisitor = PatternVariableVisitor::new();
		let results: List = LinkedList::new();
		let condition: Expression = self.base.base.wrapped_node.get_condition();
		let patterns_in_scope: PatternVariableResult = condition.accept(variable_visitor, null);
		let given_node_is_within_then_statement: bool = self.base.base.wrapped_node.get_then_stmt().contains_within_range(child);
		if given_node_is_within_then_statement {
			results.addAll(&patterns_in_scope.get_variables_introduced_if_true());
		}
		self.base.base.wrapped_node.get_else_stmt().ifPresent(|else_statement| {
			let given_node_is_within_else_statement: bool = else_statement.contains_within_range(child);
			if given_node_is_within_else_statement {
				results.addAll(&patterns_in_scope.get_variables_introduced_if_false());
			}
		});
		return results;
	}
	/// <pre>{@code
	/// if() {
	/// // Does not match here (doesn't need to, as stuff inside of the if() is likely in context..)
	/// } else if() {
	/// // Matches here
	/// } else {
	/// // Matches here
	/// }
	/// }</pre>
	/// @return true, If this is an if inside of an if...
	fn node_context_is_chained_if_else_if(&self, parent_context: &javaparser_core::com::github::javaparser::resolution::context::Context) -> bool { java::lang::instance_of::<AbstractJavaParserContext>(parent_context) && java::lang::instance_of::<IfStmt>((self as AbstractJavaParserContext<?>).get_wrapped_node()) && java::lang::instance_of::<IfStmt>((parent_context as AbstractJavaParserContext<?>).get_wrapped_node()) }
	/// <pre>{@code
	/// if() {
	/// // Does not match here (doesn't need to, as stuff inside of the if() is likely in context..)
	/// } else {
	/// // Does not match here, as the else block is a field inside of an ifstmt as opposed to child
	/// }
	/// }</pre>
	/// @return true, If this is an else inside of an if...
	fn node_context_is_immediate_child_else(&self, parent_context: &javaparser_core::com::github::javaparser::resolution::context::Context) -> bool {
		if !(java::lang::instance_of::<AbstractJavaParserContext>(parent_context)) {
			return false;
		}
		if !(java::lang::instance_of::<AbstractJavaParserContext>(self)) {
			return false;
		}
		let abstract_context: AbstractJavaParserContext<?> = self as AbstractJavaParserContext<?>;
		let abstract_parent_context: AbstractJavaParserContext<?> = parent_context as AbstractJavaParserContext<?>;
		let wrapped_node: Node = abstract_context.get_wrapped_node();
		let wrapped_parent_node: Node = abstract_parent_context.get_wrapped_node();
		if java::lang::instance_of::<IfStmt>(wrapped_parent_node) {
			let parent_if_stmt: IfStmt = wrapped_parent_node as IfStmt;
			if parent_if_stmt.get_else_stmt().isPresent() {
				let current_node_is_an_else_block: bool = parent_if_stmt.get_else_stmt().get() == wrapped_node;
				if current_node_is_an_else_block {
					return true;
				}
			}
		}
		return false;
	}
	/// <pre>{@code
	/// if() {
	/// // Does not match here (doesn't need to, as stuff inside of the if() is likely in context..)
	/// } else {
	/// // Does not match here, as the else block is a field inside of an ifstmt as opposed to child
	/// }
	/// }</pre>
	/// @return true, If this is an else inside of an if...
	fn node_context_is_then_of_if_stmt(&self, parent_context: &javaparser_core::com::github::javaparser::resolution::context::Context) -> bool {
		if !(java::lang::instance_of::<AbstractJavaParserContext>(parent_context)) {
			return false;
		}
		if !(java::lang::instance_of::<AbstractJavaParserContext>(self)) {
			return false;
		}
		let abstract_context: AbstractJavaParserContext<?> = self as AbstractJavaParserContext<?>;
		let abstract_parent_context: AbstractJavaParserContext<?> = parent_context as AbstractJavaParserContext<?>;
		let wrapped_node: Node = abstract_context.get_wrapped_node();
		let wrapped_parent_node: Node = abstract_parent_context.get_wrapped_node();
		if java::lang::instance_of::<IfStmt>(wrapped_parent_node) {
			let parent_if_stmt: IfStmt = wrapped_parent_node as IfStmt;
			let current_node_is_an_else_block: bool = parent_if_stmt.get_then_stmt() == wrapped_node;
			if current_node_is_an_else_block {
				return true;
			}
		}
		return false;
	}
	fn node_context_is_condition_of_if_stmt(&self, parent_context: &javaparser_core::com::github::javaparser::resolution::context::Context) -> bool {
		if !(java::lang::instance_of::<AbstractJavaParserContext>(parent_context)) {
			return false;
		}
		if !(java::lang::instance_of::<AbstractJavaParserContext>(self)) {
			return false;
		}
		let abstract_context: AbstractJavaParserContext<?> = self as AbstractJavaParserContext<?>;
		let abstract_parent_context: AbstractJavaParserContext<?> = parent_context as AbstractJavaParserContext<?>;
		let wrapped_node: Node = abstract_context.get_wrapped_node();
		let wrapped_parent_node: Node = abstract_parent_context.get_wrapped_node();
		if java::lang::instance_of::<IfStmt>(wrapped_parent_node) {
			let parent_if_stmt: IfStmt = wrapped_parent_node as IfStmt;
			let current_node_is_condition: bool = parent_if_stmt.get_condition() == wrapped_node;
			if current_node_is_condition {
				return true;
			}
		}
		return false;
	}
}

impl IfStatementContext {
	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::stmt::if_stmt::IfStmt, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::if_statement_context::IfStatementContext {
		let mut self_ = IfStatementContext {
			base: StatementContext::new(wrapped_node, type_solver),
		};
		self_
	}
}

impl crate::com::github::javaparser::resolution::context::Context for IfStatementContext {}