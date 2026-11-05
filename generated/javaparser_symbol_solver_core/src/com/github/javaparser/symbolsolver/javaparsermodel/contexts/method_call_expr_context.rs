use javaparser_core::com::github::javaparser::ast::node_list::NodeList;
use javaparser_core::com::github::javaparser::ast::expr::enclosed_expr::EnclosedExpr;
use javaparser_core::com::github::javaparser::ast::expr::expression::Expression;
use javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr;
use javaparser_core::com::github::javaparser::ast::expr::method_reference_expr::MethodReferenceExpr;
use javaparser_core::com::github::javaparser::ast::expr::name_expr::NameExpr;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use javaparser_core::com::github::javaparser::resolution::declarations;
use javaparser_core::com::github::javaparser::resolution::logic::functional_interface_logic::FunctionalInterfaceLogic;
use javaparser_core::com::github::javaparser::resolution::logic::method_resolution_logic::MethodResolutionLogic;
use javaparser_core::com::github::javaparser::resolution::model::lambda_argument_type_placeholder::LambdaArgumentTypePlaceholder;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::lazy_type::LazyType;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::least_upper_bound_logic::LeastUpperBoundLogic;
use javaparser_core::com::github::javaparser::utils::pair::Pair;
use java::util;
use java::util::stream::Collectors;

pub trait MethodCallExprContext: crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::expression_context::ExpressionContext {
	/// ///
	/// /// Constructors
	/// ///
	/// ///
	/// /// Public methods
	/// ///
	fn solve_generic_type(&self, name: &java::lang::String) -> java::util::Optional;
	fn to_string(&self) -> java::lang::String;
	fn resolve_method_type_parameters_from_explicit_list(&self, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver, method_usage: &mut javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
	fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	/// Phase 2 of JLS §15.12.2.7 poly-expression type inference.
	/// <p>After Phase 1 has inferred type variables from concrete (non-poly) arguments, some
	/// variables may still be unresolved — for example {@code K} in
	/// {@code groupingBy(Function<? super T, ? extends K> classifier, ...)} when {@code classifier}
	/// is a constructor or method reference.  This method performs a supplementary inference pass
	/// over every argument position that was a method or constructor reference:
	/// <ol>
	/// <li>Determine the formal parameter type at that position in {@code methodUsage} (which
	/// already reflects Phase-1 substitutions, e.g. {@code Function<? super String, ? extends K>}).
	/// <li>Obtain the SAM of that functional interface type via
	/// {@link FunctionalInterfaceLogic#getFunctionalMethod}.</li>
	/// <li>Compute the <em>actual</em> return type of the referenced callable:
	/// <ul>
	/// <li>Constructor reference ({@code X::new}): the constructed type {@code X}.</li>
	/// <li>Method reference ({@code Foo::bar}): the declared return type of the matched
	/// method obtained via {@link JavaParserFacade#toMethodUsage}.</li>
	/// </ul>
	/// </li>
	/// <li>Match the SAM's formal return type (stripping any {@code ? extends} / {@code ? super}
	/// wrapper) against the actual return type to derive additional type-variable bindings.</li>
	/// </ol>
	/// <p>Lambdas are <strong>not</strong> handled: their return type is itself context-dependent
	/// and cannot be inferred without full poly-expression inference.
	/// @param methodUsage   the partially-resolved method usage (after Phase 1)
	/// @param argumentsTypes the argument types as seen during method resolution; poly arguments
	/// are represented by {@link LambdaArgumentTypePlaceholder}
	/// @return a (possibly further refined) {@link MethodUsage} with additional type variables
	/// replaced by their inferred types
	fn infer_type_variables_from_poly_expression_arguments(&self, method_usage: &mut javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage, arguments_types: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
	fn resolve_method_type_parameters(&self, method_usage: &mut javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage, actual_param_types: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
	/*
	     * Replace formal type parameter (e.g. T) by actual type argument
	     * If there is more than one actual type argument for a formal type parameter
	     * then the type parameter list is reduced using LUB fonction.
	     */
	fn replace_type_parameter(&self, method_usage: &mut javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage, matched_type_parameters: &java::util::Map) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
	/*
	     * Update the matchedTypeParameters map from the types in reducedResolvedTypesByTypeVariable map.
	     */
	fn convert_types_parameters(&self, matched_type_parameters: &java::util::Map, reduced_resolved_types_by_type_variable: &java::util::Map);
	/*
	     * Group resolved type by the variable type. For example in Map.of("k0", 0, "k1",
	     * 1D) which is solved as static <K, V> Map<K, V> of(K k1, V v1, K k2, V v2)
	     * the type variable named V that represents the type of the first and fourth parameter
	     * must reference v1 (Integer type) and v2 (Double type).
	     */
	fn group_resolved_type_by_type_variable(&self, type_parameters: &java::util::Map) -> java::util::Map;
	/*
	     * Collect all resolved type from a type variable name
	     */
	fn find_resolved_types_by_type_variable(&self, type_variable_name: &java::lang::String, type_parameters: &java::util::Map) -> java::util::Set;
	/*
	     * Reduce all set of resolved type with LUB
	     */
	fn reduce_resolved_types_by_type_variable(&self, type_parameters: &java::util::Map) -> java::util::Map;
	fn reduce_resolved_types_with_lub(&self, resolved_types: &java::util::Set) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
	/// Attempts to match the formal type parameter {@code expectedType} against the actual argument
	/// type {@code actualType}, recording any resolved type-variable bindings in
	/// {@code matchedTypeParameters}.
	/// <p>Supported cases for {@code expectedType}:
	/// <ul>
	/// <li><b>Type variable</b> – binds the actual type to the variable after boxing primitives and
	/// replacing {@code null} with {@code Object}.
	/// When {@code actualType} is a wildcard (e.g. the intermediate accumulation type {@code ?}
	/// in {@code Collector<T, ?, R>}), capture-conversion rules apply: a bounded wildcard
	/// ({@code ? extends Foo} or {@code ? super Foo}) contributes its declared bound as the
	/// inferred type; an unbounded wildcard {@code ?} carries no type information and is
	/// skipped.</li>
	/// <li><b>Array</b> – recurses on the component type (null actual types pass through as-is,
	/// see issue #2258).</li>
	/// <li><b>Reference type</b> – recurses on each type argument when the actual type also
	/// carries type arguments.</li>
	/// <li><b>Primitive or wildcard</b> – no binding needed; returns immediately.</li>
	/// </ul>
	/// @param expectedType          formal parameter type, possibly containing type variables
	/// @param actualType            actual argument type at the call site
	/// @param matchedTypeParameters accumulator map from type-variable declarations to inferred types
	/// @throws UnsupportedOperationException if an unrecognised type combination is encountered
	fn match_type_parameters(&self, expected_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, actual_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, matched_type_parameters: &java::util::Map) /* thrown(com.github.javaparser.resolution.UnsolvedSymbolException | java.lang.IllegalStateException | java.lang.UnsupportedOperationException) */;
	fn using_parameter_types_from_scope(&self, scope: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, r#type: &mut javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, inferred_types: &java::util::Map) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
	fn apply_inferred_types(&self, r#type: &mut javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, inferred_types: &java::util::Map) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
}

pub struct MethodCallExprContext {
	base: crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::expression_context::ExpressionContext,
}

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::abstract_java_parser_context::AbstractJavaParserContext for MethodCallExprContext {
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
	fn solve_method_as_usage(&self, name: &java::lang::String, arguments_types: &java::util::List) -> java::util::Optional {
		let mut type_of_scope: ResolvedType;
		if self.base.base.wrapped_node.has_scope() {
			let scope: Expression = self.base.base.wrapped_node.get_scope().get();
			// Consider static method calls
			if java::lang::instance_of::<NameExpr>(scope) {
				let class_name: String = (scope as NameExpr).get_name().get_id();
				let r#ref: SymbolReference<ResolvedTypeDeclaration> = self.solve_type(class_name);
				if r#ref.is_solved() {
					let m: SymbolReference<ResolvedMethodDeclaration> = MethodResolutionLogic::solve_method_in_type(&r#ref.get_corresponding_declaration(), name, arguments_types)?;
					if m.is_solved() {
						let mut method_usage: MethodUsage = MethodUsage::new(&m.get_corresponding_declaration());
						method_usage = self.resolve_method_type_parameters_from_explicit_list(self.base.base.type_solver, method_usage);
						method_usage = self.resolve_method_type_parameters(method_usage, arguments_types)?;
						// Phase 2 (JLS §15.12.2.7): infer remaining type variables from poly
						// expression arguments (method/constructor references).
						method_usage = self.infer_type_variables_from_poly_expression_arguments(method_usage, arguments_types);
						return Optional::of(method_usage);
					}
					return Err(UnsolvedSymbolException::new(&r#ref.get_corresponding_declaration().toString(), "Method '" + name + "' with parameterTypes " + arguments_types));
				}
			}
			// Scope is present -- search/solve within that type
			type_of_scope = JavaParserFacade::get(self.base.base.type_solver).get_type(scope)?;
		} else {
			// Scope not present -- search/solve within itself.
			type_of_scope = JavaParserFacade::get(self.base.base.type_solver).get_type_of_this_in(self.base.base.wrapped_node);
		}
		// we can replace the parameter types from the scope into the typeParametersValues
		let inferred_types: Map = HashMap::new();
		for i in 0..arguments_types.size() {
			// by replacing types I can also find new equivalences
			// for example if I replace T=U with String because I know that T=String I can derive that also U equal
			// String
			let original_argument_type: ResolvedType = arguments_types.get(i);
			let updated_argument_type: ResolvedType = self.using_parameter_types_from_scope(type_of_scope, original_argument_type, inferred_types);
			arguments_types.set(i, updated_argument_type);
		}
		for i in 0..arguments_types.size() {
			let updated_argument_type: ResolvedType = self.apply_inferred_types(&arguments_types.get(i), inferred_types);
			arguments_types.set(i, updated_argument_type);
		}
		return self.solve_method_as_usage(type_of_scope, name, arguments_types, self);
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

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::expression_context::ExpressionContext for MethodCallExprContext {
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

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::method_call_expr_context::MethodCallExprContext for MethodCallExprContext {
	/// ///
	/// /// Constructors
	/// ///
	/// ///
	/// /// Public methods
	/// ///
	fn solve_generic_type(&self, name: &java::lang::String) -> java::util::Optional {
		let node_scope: Optional = self.base.base.wrapped_node.get_scope();
		if !node_scope.isPresent() {
			return Optional::empty();
		}
		// Method calls can have generic types defined, for example: {@code expr.<T1, T2>method(x, y, z);} or {@code
		// super.<T, E>check2(val1, val2).}
		let type_of_scope: ResolvedType = JavaParserFacade::get(self.base.base.type_solver).get_type(&node_scope.get())?;
		let resolved_type: Optional = type_of_scope.as_reference_type()?.get_generic_parameter_by_name(name);
		// {@code solveGenericTypeInParent()})
		return resolved_type;
	}
	fn to_string(&self) -> java::lang::String { "MethodCallExprContext{wrapped=" + self.base.base.wrapped_node + "}" }
	fn resolve_method_type_parameters_from_explicit_list(&self, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver, method_usage: &mut javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage {
		if self.base.base.wrapped_node.get_type_arguments().isPresent() {
			/* final */ let type_arguments: List = ArrayList::new();
			for ty in self.base.base.wrapped_node.get_type_arguments().get() {
				type_arguments.add(&JavaParserFacade::get(type_solver).convert_to_usage(ty));
			}
			let ty_param_decls: List = method_usage.get_declaration().get_type_parameters();
			if ty_param_decls.size() == type_arguments.size() {
				for i in 0..ty_param_decls.size() {
					method_usage = method_usage.replace_type_parameter(&ty_param_decls.get(i), &type_arguments.get(i))?;
				}
			}
		}
		return method_usage;
	}
	fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let mut rrtds: Collection = self.find_type_declarations(&self.base.base.wrapped_node.get_scope())?;
		if rrtds.isEmpty() {
			// if the bounds of a type parameter are empty, then the bound is implicitly "extends Object"
			// we don't make this _ex_plicit in the data representation because that would affect codegen
			// and make everything generate like <T extends Object> instead of <T>
			// https://github.com/javaparser/javaparser/issues/2044
			rrtds = Collections::singleton(&self.base.base.type_solver.get_solved_java_lang_object()?);
		}
		for rrtd in rrtds {
			let res: SymbolReference<ResolvedMethodDeclaration> = MethodResolutionLogic::solve_method_in_type(rrtd, name, arguments_types, false)?;
			if res.is_solved() {
				return res;
			}
		}
		return SymbolReference::unsolved();
	}
	/// Phase 2 of JLS §15.12.2.7 poly-expression type inference.
	/// <p>After Phase 1 has inferred type variables from concrete (non-poly) arguments, some
	/// variables may still be unresolved — for example {@code K} in
	/// {@code groupingBy(Function<? super T, ? extends K> classifier, ...)} when {@code classifier}
	/// is a constructor or method reference.  This method performs a supplementary inference pass
	/// over every argument position that was a method or constructor reference:
	/// <ol>
	/// <li>Determine the formal parameter type at that position in {@code methodUsage} (which
	/// already reflects Phase-1 substitutions, e.g. {@code Function<? super String, ? extends K>}).
	/// <li>Obtain the SAM of that functional interface type via
	/// {@link FunctionalInterfaceLogic#getFunctionalMethod}.</li>
	/// <li>Compute the <em>actual</em> return type of the referenced callable:
	/// <ul>
	/// <li>Constructor reference ({@code X::new}): the constructed type {@code X}.</li>
	/// <li>Method reference ({@code Foo::bar}): the declared return type of the matched
	/// method obtained via {@link JavaParserFacade#toMethodUsage}.</li>
	/// </ul>
	/// </li>
	/// <li>Match the SAM's formal return type (stripping any {@code ? extends} / {@code ? super}
	/// wrapper) against the actual return type to derive additional type-variable bindings.</li>
	/// </ol>
	/// <p>Lambdas are <strong>not</strong> handled: their return type is itself context-dependent
	/// and cannot be inferred without full poly-expression inference.
	/// @param methodUsage   the partially-resolved method usage (after Phase 1)
	/// @param argumentsTypes the argument types as seen during method resolution; poly arguments
	/// are represented by {@link LambdaArgumentTypePlaceholder}
	/// @return a (possibly further refined) {@link MethodUsage} with additional type variables
	/// replaced by their inferred types
	fn infer_type_variables_from_poly_expression_arguments(&self, method_usage: &mut javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage, arguments_types: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage {
		let call_args: NodeList<Expression> = self.base.base.wrapped_node.get_arguments();
		if call_args == null || call_args.is_empty() {
			return method_usage;
		}
		// Determine how many positional (non-vararg) parameters to iterate over
		let param_count: i32 = if method_usage.get_declaration().has_variadic_parameter() { method_usage.get_declaration().get_number_of_params() - 1 } else { method_usage.get_declaration().get_number_of_params() };
		let poly_derived_values: Map = HashMap::new();
		for i in 0..Math::min(param_count, &Math::min(&arguments_types.size(), &call_args.size())) {
			// Identify poly-expression arguments directly from the AST: in solveMethodAsUsage,
			// method/constructor references are already resolved to their formal parameter type
			// (via getType(param, false)), so they do NOT appear as LambdaArgumentTypePlaceholder.
			// We therefore check the original AST node instead.
			let mut raw_arg: Expression = call_args.get(i);
			while java::lang::instance_of::<EnclosedExpr>(raw_arg) {
				raw_arg = (raw_arg as EnclosedExpr).get_inner();
			}
			if !raw_arg.is_method_reference_expr() {
				continue;
			}
			// Obtain the formal functional interface type with Phase-1 substitutions applied
			let formal_param_type: ResolvedType = method_usage.get_param_type(i);
			let sam_opt: Optional = FunctionalInterfaceLogic::get_functional_method(formal_param_type);
			if !sam_opt.isPresent() {
				continue;
			}
			// getFunctionalMethod returns the SAM of the raw type declaration; substitute the
			// type arguments from formalParamType so that the SAM's return type reflects the
			// actual type arguments (e.g. "? extends K", not the raw "R").
			let mut sam: MethodUsage = sam_opt.get();
			if formal_param_type.is_reference_type() {
				for type_param_entry in formal_param_type.as_reference_type()?.get_type_parameters_map() {
					sam = sam.replace_type_parameter(type_param_entry.a, type_param_entry.b)?;
				}
			}
			let sam_return_type: ResolvedType = sam.return_type();
			if sam_return_type.is_void() {
				continue;
			}
			// Unwrap a bounded wildcard on the SAM return type so that matchTypeParameters can
			// bind the inner type variable.  E.g. "? extends K" → "K", "? super K" → "K".
			let mut sam_return_effective: ResolvedType = sam_return_type;
			if sam_return_type.is_wildcard() && sam_return_type.as_wildcard()?.is_bounded() {
				sam_return_effective = sam_return_type.as_wildcard()?.get_bounded_type()?;
			}
			let r#ref: MethodReferenceExpr = raw_arg.as_method_reference_expr()?;
			let mut actual_return_type: ResolvedType = null;
			if "new".equals(&r#ref.get_identifier()) {
				// Constructor reference X::new always returns the constructed type X
				let r0 = 'try0: {
					actual_return_type = r#ref.get_scope().calculate_resolved_type();
					break 'try0 Ok(());
				};
				match r0 {
					Err(e) if java::lang::instance_of::<Exception>(e) => {// Unable to resolve the constructed type — skip this argument
					},
					Err(_) => (),
					Ok(_) => (),
				}
			} else {
				// that the method lookup can match the correct overload.
				let r1 = 'try1: {
					let sam_param_types: List = ArrayList::new();
					for j in 0..sam.get_no_params() {
						let mut pt: ResolvedType = sam.get_param_type(j);
						if pt.is_wildcard() && match pt.as_wildcard() {
							Err(e) => break 'try1 Err(e),
							Ok(s) => s,
						}.is_bounded() {
							pt = match match pt.as_wildcard() {
								Err(e) => break 'try1 Err(e),
								Ok(s) => s,
							}.get_bounded_type() {
								Err(e) => break 'try1 Err(e),
								Ok(s) => s,
							};
						}
						sam_param_types.add(pt);
					}
					actual_return_type = match JavaParserFacade::get(self.base.base.type_solver).to_method_usage(r#ref, sam_param_types) {
						Err(e) => break 'try1 Err(e),
						Ok(s) => s,
					}.return_type();
					break 'try1 Ok(());
				};
				match r1 {
					Err(e) if java::lang::instance_of::<Exception>(e) => {// Unable to resolve — skip this argument
					},
					Err(_) => (),
					Ok(_) => (),
				}
			}
			if actual_return_type == null {
				continue;
			}
			// Match the effective SAM return type against the actual return type to derive bindings
			let r2 = 'try2: {
				if let Err(e) = self.match_type_parameters(sam_return_effective, actual_return_type, poly_derived_values) {
					return Err(e);
				};
				break 'try2 Ok(());
			};
			match r2 {
				Err(e) if java::lang::instance_of::<Exception>(e) => {// Mismatch or unsupported combination — skip this argument
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		for entry in poly_derived_values.entrySet() {
			method_usage = match method_usage.replace_type_parameter(&entry.getKey(), &entry.getValue()) {
				Err(e) => break 'try2 Err(e),
				Ok(s) => s,
			};
		}
		return method_usage;
	}
	fn resolve_method_type_parameters(&self, method_usage: &mut javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage, actual_param_types: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage {
		let matched_type_parameters: Map = HashMap::new();
		if method_usage.get_declaration().has_variadic_parameter() {
			if actual_param_types.size() == method_usage.get_declaration().get_number_of_params() {
				// the varargs parameter is an Array, so extract the inner type
				let mut expected_type: ResolvedType = method_usage.get_declaration().get_last_param()?.get_type().as_array_type()?.get_component_type();
				// the varargs corresponding type can be either T or Array<T>
				// for example
				// Arrays.aslist(int[]{1}) must returns List<int[]>
				// but Arrays.aslist(String[]{""}) must returns List<String>
				// Arrays.asList() accept generic type T. Since Java generics work only on
				// reference types (object types), not on primitives, and int[] is an object
				// then Arrays.aslist(int[]{1}) returns List<int[]>
				let last_actual_param_type: ResolvedType = actual_param_types.get(actual_param_types.size() - 1);
				let mut actual_type: ResolvedType = last_actual_param_type;
				if last_actual_param_type.is_array() {
					let component_type: ResolvedType = last_actual_param_type.as_array_type()?.get_component_type();
					// then the actual type is the component type (in the example above 'int')
					if (component_type.is_reference_type() && java::lang::class_of::<ResolvedTypeVariable>().isInstance(expected_type)) || (!component_type.is_reference_type() && !java::lang::class_of::<ResolvedTypeVariable>().isInstance(expected_type)) || (component_type.is_reference_type() && expected_type.is_assignable_by(component_type)) {
						actual_type = last_actual_param_type.as_array_type()?.get_component_type();
					}
				}
				if !expected_type.is_assignable_by(actual_type) {
					for tp in method_usage.get_declaration().get_type_parameters() {
						expected_type = MethodResolutionLogic::replace_type_param(expected_type, tp, self.base.base.type_solver)?;
					}
				}
				if !expected_type.is_assignable_by(actual_type) {
					// ok, then it needs to be wrapped
					return Err(UnsupportedOperationException::new(&String::format("Unable to resolve the type typeParametersValues in a MethodUsage. Expected type: %s, Actual type: %s. Method Declaration: %s. MethodUsage: %s", expected_type, actual_type, &method_usage.get_declaration(), method_usage)));
				}
				// match only the varargs type
				self.match_type_parameters(expected_type, actual_type, matched_type_parameters)?;
			} else if method_usage.get_declaration().get_number_of_params() == 1 {
				// In this case the method declares only one parameter which is a variadic parameter.
				// At this stage we can consider that the actual parameters all have the same type.
				let expected_type: ResolvedType = method_usage.get_declaration().get_last_param()?.get_type().as_array_type()?.get_component_type();
				// type information about the parameters
				if actual_param_types.isEmpty() {
					return method_usage;
				}
				let actual_type: ResolvedType = actual_param_types.get(actual_param_types.size() - 1);
				if !expected_type.is_assignable_by(actual_type) {
					return Err(UnsupportedOperationException::new(&String::format("Unable to resolve the type typeParametersValues in a MethodUsage. Expected type: %s, Actual type: %s. Method Declaration: %s. MethodUsage: %s", expected_type, actual_type, &method_usage.get_declaration(), method_usage)));
				}
				self.match_type_parameters(expected_type, actual_type, matched_type_parameters)?;
				return self.replace_type_parameter(method_usage, matched_type_parameters);
			} else {
				return method_usage;
			}
		}
		let until: i32 = if method_usage.get_declaration().has_variadic_parameter() { actual_param_types.size() - 1 } else { actual_param_types.size() };
		for i in 0..until {
			let expected_type: ResolvedType = method_usage.get_param_type(i);
			let actual_type: ResolvedType = actual_param_types.get(i);
			self.match_type_parameters(expected_type, actual_type, matched_type_parameters)?;
		}
		method_usage = self.replace_type_parameter(method_usage, matched_type_parameters);
		return method_usage;
	}
	/*
	     * Replace formal type parameter (e.g. T) by actual type argument
	     * If there is more than one actual type argument for a formal type parameter
	     * then the type parameter list is reduced using LUB fonction.
	     */
	fn replace_type_parameter(&self, method_usage: &mut javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage, matched_type_parameters: &java::util::Map) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage {
		// first group all resolved types by type variable
		let resolved_types_by_type_variable: Map = self.group_resolved_type_by_type_variable(matched_type_parameters);
		// then reduce the list of resolved types with the least upper bound logic
		let reduced_resolved_types_by_type_variable: Map = self.reduce_resolved_types_by_type_variable(resolved_types_by_type_variable);
		// then replace resolved type by the reduced type for each type variable
		self.convert_types_parameters(matched_type_parameters, reduced_resolved_types_by_type_variable);
		// finally replace type parameters
		for tp in matched_type_parameters.keySet() {
			method_usage = method_usage.replace_type_parameter(tp, &matched_type_parameters.get(tp))?;
		}
		return method_usage;
	}
	/*
	     * Update the matchedTypeParameters map from the types in reducedResolvedTypesByTypeVariable map.
	     */
	fn convert_types_parameters(&self, matched_type_parameters: &java::util::Map, reduced_resolved_types_by_type_variable: &java::util::Map) {
		for tp in matched_type_parameters.keySet() {
			let type_parameter_name: String = tp.get_name();
			let replacement: bool = reduced_resolved_types_by_type_variable.keySet().contains(type_parameter_name);
			if replacement {
				matched_type_parameters.put(tp, &reduced_resolved_types_by_type_variable.get(type_parameter_name));
			}
		}
	}
	/*
	     * Group resolved type by the variable type. For example in Map.of("k0", 0, "k1",
	     * 1D) which is solved as static <K, V> Map<K, V> of(K k1, V v1, K k2, V v2)
	     * the type variable named V that represents the type of the first and fourth parameter
	     * must reference v1 (Integer type) and v2 (Double type).
	     */
	fn group_resolved_type_by_type_variable(&self, type_parameters: &java::util::Map) -> java::util::Map {
		let resolved_types_by_type_variable: Map = HashMap::new();
		for tp in type_parameters.keySet() {
			let type_parameter_name: String = tp.get_name();
			let already_collected: bool = resolved_types_by_type_variable.keySet().contains(type_parameter_name);
			if !already_collected {
				let resolved_types: Set = self.find_resolved_types_by_type_variable(type_parameter_name, type_parameters);
				resolved_types_by_type_variable.put(type_parameter_name, resolved_types);
			}
		}
		return resolved_types_by_type_variable;
	}
	/*
	     * Collect all resolved type from a type variable name
	     */
	fn find_resolved_types_by_type_variable(&self, type_variable_name: &java::lang::String, type_parameters: &java::util::Map) -> java::util::Set { type_parameters.keySet().stream().filter(|resolved_type_parameter_declaration| resolved_type_parameter_declaration.get_name().equals(type_variable_name)).map(|resolved_type_parameter_declaration| type_parameters.get(resolved_type_parameter_declaration)).collect(&Collectors::toSet()) }
	/*
	     * Reduce all set of resolved type with LUB
	     */
	fn reduce_resolved_types_by_type_variable(&self, type_parameters: &java::util::Map) -> java::util::Map {
		let reduced_resolved_types_list: Map = HashMap::new();
		for type_parameter_name in type_parameters.keySet() {
			let r#type: ResolvedType = self.reduce_resolved_types_with_lub(&type_parameters.get(type_parameter_name));
			reduced_resolved_types_list.put(type_parameter_name, r#type);
		}
		return reduced_resolved_types_list;
	}
	fn reduce_resolved_types_with_lub(&self, resolved_types: &java::util::Set) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType { LeastUpperBoundLogic::of().lub(resolved_types)? }
	/// Attempts to match the formal type parameter {@code expectedType} against the actual argument
	/// type {@code actualType}, recording any resolved type-variable bindings in
	/// {@code matchedTypeParameters}.
	/// <p>Supported cases for {@code expectedType}:
	/// <ul>
	/// <li><b>Type variable</b> – binds the actual type to the variable after boxing primitives and
	/// replacing {@code null} with {@code Object}.
	/// When {@code actualType} is a wildcard (e.g. the intermediate accumulation type {@code ?}
	/// in {@code Collector<T, ?, R>}), capture-conversion rules apply: a bounded wildcard
	/// ({@code ? extends Foo} or {@code ? super Foo}) contributes its declared bound as the
	/// inferred type; an unbounded wildcard {@code ?} carries no type information and is
	/// skipped.</li>
	/// <li><b>Array</b> – recurses on the component type (null actual types pass through as-is,
	/// see issue #2258).</li>
	/// <li><b>Reference type</b> – recurses on each type argument when the actual type also
	/// carries type arguments.</li>
	/// <li><b>Primitive or wildcard</b> – no binding needed; returns immediately.</li>
	/// </ul>
	/// @param expectedType          formal parameter type, possibly containing type variables
	/// @param actualType            actual argument type at the call site
	/// @param matchedTypeParameters accumulator map from type-variable declarations to inferred types
	/// @throws UnsupportedOperationException if an unrecognised type combination is encountered
	fn match_type_parameters(&self, expected_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, actual_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, matched_type_parameters: &java::util::Map) /* thrown(com.github.javaparser.resolution.UnsolvedSymbolException | java.lang.IllegalStateException | java.lang.UnsupportedOperationException) */ {
		if expected_type.is_type_variable() {
			let mut r#type: ResolvedType = actual_type;
			// in case of primitive type, the expected type must be compared with the boxed type of the actual type
			if r#type.is_primitive() {
				let resolved_typedeclaration: ResolvedReferenceTypeDeclaration = self.base.base.type_solver.solve_type(&r#type.as_primitive()?.get_box_type_q_name())?;
				r#type = ReferenceTypeImpl::new(resolved_typedeclaration);
			}
			/* 
	             * "a value of the null type (the null reference is the only such value) may be assigned to any reference type, resulting in a null reference of that type"
	             * https://docs.oracle.com/javase/specs/jls/se15/html/jls-5.html#jls-5.2
	             */ 
			if r#type.is_null() {
				let resolved_typedeclaration: ResolvedReferenceTypeDeclaration = self.base.base.type_solver.get_solved_java_lang_object()?;
				r#type = ReferenceTypeImpl::new(resolved_typedeclaration);
			}
			// since no concrete type can be inferred from '?' alone (issue #3751).
			if r#type.is_wildcard() {
				let wildcard: ResolvedWildcard = r#type.as_wildcard()?;
				if wildcard.is_bounded() {
					matched_type_parameters.put(&expected_type.as_type_parameter()?, &wildcard.get_bounded_type()?);
				}
				return;
			}
			if !r#type.is_type_variable() && !r#type.is_reference_type() && !r#type.is_array() {
				return Err(UnsupportedOperationException::new(&r#type.getClass().getCanonicalName()));
			}
			matched_type_parameters.put(&expected_type.as_type_parameter()?, r#type);
		} else if expected_type.is_array() {
			// Issue 2258 : NullType must not fail this search
			if !(actual_type.is_array() || actual_type.is_null()) {
				return Err(UnsupportedOperationException::new(&actual_type.getClass().getCanonicalName()));
			}
			self.match_type_parameters(&expected_type.as_array_type()?.get_component_type(), if actual_type.is_null() { actual_type } else { actual_type.as_array_type()?.get_component_type() }, matched_type_parameters)?;
		} else if expected_type.is_reference_type() {
			// extends classY<Integer>"
			if actual_type.is_reference_type() && actual_type.as_reference_type()?.type_parameters_values().size() > 0 {
				let mut i: i32 = 0;
				for tp in expected_type.as_reference_type()?.type_parameters_values() {
					self.match_type_parameters(tp, &actual_type.as_reference_type()?.type_parameters_values().get(i), matched_type_parameters)?;
					i += 1;
				}
			}
		} else if expected_type.is_primitive() {// nothing to do
		} else if expected_type.is_wildcard() {// nothing to do
		} else {
			return Err(UnsupportedOperationException::new(&expected_type.getClass().getCanonicalName()));
		}
	}
	fn using_parameter_types_from_scope(&self, scope: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, r#type: &mut javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, inferred_types: &java::util::Map) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if r#type.is_reference_type() {
			for entry in r#type.as_reference_type()?.get_type_parameters_map() {
				if entry.a.declared_on_type() && scope.is_reference_type() && scope.as_reference_type()?.get_generic_parameter_by_name(&entry.a.get_name()).isPresent() {
					r#type = r#type.replace_type_variables(entry.a, &scope.as_reference_type()?.get_generic_parameter_by_name(&entry.a.get_name()).get(), inferred_types);
				}
			}
		}
		return r#type;
	}
	fn apply_inferred_types(&self, r#type: &mut javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, inferred_types: &java::util::Map) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		for tp in inferred_types.keySet() {
			r#type = r#type.replace_type_variables(tp, &inferred_types.get(tp), inferred_types);
		}
		return r#type;
	}
}

impl MethodCallExprContext {
	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::method_call_expr_context::MethodCallExprContext {
		let mut self_ = MethodCallExprContext {
			base: ExpressionContext::new(wrapped_node, type_solver),
		};
		self_
	}
}

impl crate::com::github::javaparser::resolution::context::Context for MethodCallExprContext {}