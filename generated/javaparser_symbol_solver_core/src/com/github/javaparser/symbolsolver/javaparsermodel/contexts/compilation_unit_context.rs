use javaparser_core::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use javaparser_core::com::github::javaparser::ast::import_declaration::ImportDeclaration;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::type_declaration::TypeDeclaration;
use javaparser_core::com::github::javaparser::ast::expr::name::Name;
use javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations;
use javaparser_core::com::github::javaparser::resolution::logic::method_resolution_logic::MethodResolutionLogic;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_class_declaration::JavaParserClassDeclaration;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_interface_declaration::JavaParserInterfaceDeclaration;
use crate::com::github::javaparser::symbolsolver::resolution::symbol_solver::SymbolSolver;
use java::util::ArrayList;
use java::util::LinkedList;
use java::util::List;
use java::util::stream::Collectors;

/// @author Federico Tomassetti
pub trait CompilationUnitContext: crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::abstract_java_parser_context::AbstractJavaParserContext {
	// Contains the names of static import declarations with asterisks that have
	// already been resolved. The aim is to keep a history of name searches for the
	// same resolution attempt in order to avoid a recursive issue leading to a
	/// ///
	/// /// Static methods
	/// ///
	/// ///
	/// /// Constructors
	/// ///
	/// ///
	/// /// Public methods
	/// ///
	fn solve_symbol(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn is_already_resolved(&self, q_name: &java::lang::String) -> bool;
	fn solve_type(&self, name: &java::lang::String, type_arguments: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	/*
	     * Returns true if the name contains 'dot' separator.
	     */
	fn is_composite_name(&self, name: &java::lang::String) -> bool;
	/*
	     * Look for member classes/interfaces of types in this compilation unit.
	     */
	fn solve_type_from_outer_most_ref(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	/*
	     * Look for member classes/interfaces of types defined in another compilation unit.
	     */
	fn solve_external_type_from_outer_most_ref(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn q_name(&self, r#type: &javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType) -> java::lang::String;
	fn q_name(&self, name: &javaparser_core::com::github::javaparser::ast::expr::name::Name) -> java::lang::String;
	fn to_simple_name(&self, q_name: &java::lang::String) -> java::lang::String;
	fn package_name(&self, q_name: &java::lang::String) -> java::lang::String;
	fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
	fn fields_exposed_to_child(&self, child: &javaparser_core::com::github::javaparser::ast::node::Node) -> java::util::List;
	/// ///
	/// /// Private methods
	/// ///
	fn get_type(&self, q_name: &java::lang::String) -> java::lang::String;
	fn get_member(&self, q_name: &java::lang::String) -> java::lang::String;
}

pub struct CompilationUnitContext {
	base: crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::abstract_java_parser_context::AbstractJavaParserContext,
}

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::abstract_java_parser_context::AbstractJavaParserContext for CompilationUnitContext {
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
		return if self.base.wrapped_node != null { self.base.wrapped_node.equals(that.wrappedNode) } else { that.wrappedNode == null };
	}
	fn hash_code(&self) -> i32 { if self.base.wrapped_node == null { 0 } else { self.base.wrapped_node.hash_code() } }
	fn get_parent(&self) -> java::util::Optional {
		let parent_node: Node = self.base.wrapped_node.get_parent_node().orElse(null);
		// context.
		if java::lang::instance_of::<MethodCallExpr>(parent_node) {
			let parent_call: MethodCallExpr = parent_node as MethodCallExpr;
			let found: bool = parent_call.get_arguments().contains(self.base.wrapped_node);
			if found {
				let mut not_method: Node = parent_node;
				while java::lang::instance_of::<MethodCallExpr>(not_method) {
					not_method = javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(not_method);
				}
				return Optional::of(&JavaParserFactory::get_context(not_method, self.base.type_solver)?);
			}
		}
		let mut not_method_node: Node = parent_node;
		// a receiver (i.e., outer.new Inner()), as identified by hasScope.
		while java::lang::instance_of::<MethodCallExpr>(not_method_node) || java::lang::instance_of::<FieldAccessExpr>(not_method_node) || (java::lang::instance_of::<ObjectCreationExpr>(not_method_node) && not_method_node.has_scope()) || (not_method_node != null && not_method_node.has_scope() && self.get_scope(not_method_node).equals(self.base.wrapped_node)) {
			not_method_node = not_method_node.get_parent_node().orElse(null);
		}
		if not_method_node == null {
			return Optional::empty();
		}
		let parent_context: Context = JavaParserFactory::get_context(not_method_node, self.base.type_solver)?;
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
					let decl: JavaParserTypePatternDeclaration = JavaParserSymbolDeclaration::pattern_var(type_pattern_expr, self.base.type_solver);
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
				type_of_scope = match JavaParserFacade::get(self.base.type_solver).get_type(scope) {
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
					break 'try0 Err(UnsolvedSymbolException::new(&scope.to_string()?, &self.base.wrapped_node.to_string()?, e));
				},
				Err(_) => (),
				Ok(_) => (),
			}
			if type_of_scope.is_wildcard() {
				if type_of_scope.as_wildcard()?.is_extends() || type_of_scope.as_wildcard()?.is_super() {
					// TODO: Figure out if it is appropriate to remove the orElseThrow() -- if so, how...
					return java::util::Collections::singletonList(&type_of_scope.as_wildcard()?.get_bounded_type()?.as_reference_type()?.get_type_declaration().orElseThrow(|| RuntimeException::new("TypeDeclaration unexpectedly empty.")));
				}
				return java::util::Collections::singletonList(&self.base.type_solver.get_solved_java_lang_object()?);
			}
			if type_of_scope.is_array() {
				// method call on array are Object methods
				return java::util::Collections::singletonList(&self.base.type_solver.get_solved_java_lang_object()?);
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
						result.add(&self.base.type_solver.get_solved_java_lang_object()?);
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
							result.add(&self.base.type_solver.get_solved_java_lang_object()?);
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
		let mut type_of_scope: ResolvedType = JavaParserFacade::get(self.base.type_solver).get_type_of_this_in(self.base.wrapped_node);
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
	fn get_wrapped_node(&self) -> N { self.base.wrapped_node }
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
		let context: Context = JavaParserFactory::get_context(parent, self.base.type_solver)?;
		let pattern_variables_exposed_to_wrapped_node: List = context.type_pattern_exprs_exposed_to_child(self.base.wrapped_node);
		for type_pattern_expr in pattern_variables_exposed_to_wrapped_node {
			if type_pattern_expr.get_name_as_string().equals(name) {
				return SymbolReference::solved(&JavaParserSymbolDeclaration::pattern_var(type_pattern_expr, self.base.type_solver));
			}
		}
		return SymbolReference::unsolved();
	}
	fn type_pattern_exprs_exposed_from_children(&self) -> java::util::List {
		let variable_visitor: PatternVariableVisitor = PatternVariableVisitor::new();
		return self.base.wrapped_node.accept(variable_visitor, null).get_variables_introduced_if_true();
	}
	fn negated_type_pattern_exprs_exposed_from_children(&self) -> java::util::List {
		let variable_visitor: PatternVariableVisitor = PatternVariableVisitor::new();
		return self.base.wrapped_node.accept(variable_visitor, null).get_variables_introduced_if_false();
	}
}

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::compilation_unit_context::CompilationUnitContext for CompilationUnitContext {
	// Contains the names of static import declarations with asterisks that have
	// already been resolved. The aim is to keep a history of name searches for the
	// same resolution attempt in order to avoid a recursive issue leading to a
	/// ///
	/// /// Static methods
	/// ///
	/// ///
	/// /// Constructors
	/// ///
	/// ///
	/// /// Public methods
	/// ///
	fn solve_symbol(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		// solve absolute references
		let mut it_name: String = name;
		while it_name.contains(".") {
			let type_name: String = self.get_type(it_name)?;
			let member_name: String = self.get_member(it_name)?;
			let r#type: SymbolReference<ResolvedTypeDeclaration> = self.solve_type(type_name);
			if r#type.is_solved() {
				return SymbolSolver::new(self.base.type_solver).solve_symbol_in_type(&r#type.get_corresponding_declaration(), member_name);
			}
			it_name = type_name;
		}
		// Look among statically imported values
		for import_decl in self.base.wrapped_node.get_imports() {
			if import_decl.is_static() {
				if import_decl.is_asterisk() {
					let q_name: String = import_decl.get_name_as_string();
					// loop via circular dependencies.
					if !self.is_already_resolved(q_name) {
						crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::compilation_unit_context::resolvedStaticImport.get().add(q_name);
						let imported_type: ResolvedTypeDeclaration = self.base.type_solver.solve_type(q_name)?;
						let r#ref: SymbolReference<? extends ResolvedValueDeclaration> = SymbolSolver::new(self.base.type_solver).solve_symbol_in_type(imported_type, name);
						if r#ref.is_solved() {
							// clear the search history
							crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::compilation_unit_context::resolvedStaticImport.remove();
							return r#ref;
						}
					}
				} else {
					let whole: String = import_decl.get_name_as_string();
					// split in field/method name and type name
					let member_name: String = self.get_member(whole)?;
					let type_name: String = self.get_type(whole)?;
					if member_name.equals(name) {
						let imported_type: ResolvedTypeDeclaration = self.base.type_solver.solve_type(type_name)?;
						return SymbolSolver::new(self.base.type_solver).solve_symbol_in_type(imported_type, member_name);
					}
				}
			}
		}
		// Clear of the search history because we don't want this context to be reused
		// in another search.
		crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::compilation_unit_context::resolvedStaticImport.remove();
		return SymbolReference::unsolved();
	}
	fn is_already_resolved(&self, q_name: &java::lang::String) -> bool { crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::compilation_unit_context::resolvedStaticImport.get().contains(q_name) }
	fn solve_type(&self, name: &java::lang::String, type_arguments: &java::util::List) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		if self.base.wrapped_node.get_types() != null {
			// interface in this compilation unit called "A".
			for r#type in self.base.wrapped_node.get_types() {
				if r#type.get_name().get_id().equals(name) || r#type.get_fully_qualified_name().map(|qualified| qualified.equals(name)).orElse(false) {
					return SymbolReference::solved(&JavaParserFacade::get(self.base.type_solver).get_type_declaration(r#type));
				}
			}
			// this method for the remaining part of the given name.
			if self.is_composite_name(name) {
				let r#ref: SymbolReference<ResolvedTypeDeclaration> = self.solve_type_from_outer_most_ref(name);
				if r#ref != null && r#ref.is_solved() {
					return r#ref;
				}
			}
		}
		// Inspect imports for matches, prior to inspecting other classes within the package (per issue #1526)
		let dot_pos: i32 = name.indexOf('.');
		let prefix: String = if self.is_composite_name(name) { name.substring(0, dot_pos) } else { null };
		// look into single type imports
		for import_decl in self.base.wrapped_node.get_imports() {
			if !import_decl.is_asterisk() {
				let mut q_name: String = import_decl.get_name_as_string();
				let default_package: bool = !import_decl.get_name().get_qualifier().isPresent();
				let mut found: bool = !default_package && import_decl.get_name().get_identifier().equals(name);
				if !found && prefix != null {
					found = q_name.endsWith("." + prefix);
					if found {
						q_name = q_name + name.substring(dot_pos);
					}
				}
				if found {
					let r#ref: SymbolReference<ResolvedReferenceTypeDeclaration> = self.base.type_solver.try_to_solve_type(q_name);
					if r#ref != null && r#ref.is_solved() {
						return SymbolReference::adapt(r#ref, java::lang::class_of::<ResolvedTypeDeclaration>());
					}
				}
			}
		}
		// Look in current package
		if self.base.wrappedNode.get_package_declaration().isPresent() {
			let q_name: String = self.base.wrappedNode.get_package_declaration().get().get_name_as_string() + "." + name;
			let r#ref: SymbolReference<ResolvedReferenceTypeDeclaration> = self.base.type_solver.try_to_solve_type(q_name);
			if r#ref != null && r#ref.is_solved() {
				return SymbolReference::adapt(r#ref, java::lang::class_of::<ResolvedTypeDeclaration>());
			}
		} else {
			// look for classes in the default package
			if self.is_composite_name(name) {
				let r#ref: SymbolReference<ResolvedTypeDeclaration> = self.solve_external_type_from_outer_most_ref(name);
				if r#ref != null && r#ref.is_solved() {
					return r#ref;
				}
			} else {
				let q_name: String = name;
				let r#ref: SymbolReference<ResolvedReferenceTypeDeclaration> = self.base.type_solver.try_to_solve_type(q_name);
				if r#ref != null && r#ref.is_solved() {
					return SymbolReference::adapt(r#ref, java::lang::class_of::<ResolvedTypeDeclaration>());
				}
			}
		}
		// look into asterisk imports on demand
		for import_decl in self.base.wrapped_node.get_imports() {
			if import_decl.is_asterisk() {
				let q_name: String = import_decl.get_name_as_string() + "." + name;
				let r#ref: SymbolReference<ResolvedReferenceTypeDeclaration> = self.base.type_solver.try_to_solve_type(q_name);
				if r#ref != null && r#ref.is_solved() {
					return SymbolReference::adapt(r#ref, java::lang::class_of::<ResolvedTypeDeclaration>());
				}
			}
		}
		// look into module imports on demand
		for import_decl in self.base.wrapped_node.get_imports() {
			if import_decl.is_module() {
				let r#ref: SymbolReference<ResolvedReferenceTypeDeclaration> = self.base.type_solver.try_to_solve_type_in_module(&import_decl.get_name_as_string(), name);
				if r#ref != null && r#ref.is_solved() {
					return SymbolReference::adapt(r#ref, java::lang::class_of::<ResolvedTypeDeclaration>());
				}
			}
		}
		// Look in the java.lang package
		let r#ref: SymbolReference<ResolvedReferenceTypeDeclaration> = self.base.type_solver.try_to_solve_type(crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::compilation_unit_context::CompilationUnitContext::DEFAULT_PACKAGE + "." + name);
		if r#ref != null && r#ref.is_solved() {
			return SymbolReference::adapt(r#ref, java::lang::class_of::<ResolvedTypeDeclaration>());
		}
		if self.is_composite_name(name) {
			return SymbolReference::adapt(&self.base.type_solver.try_to_solve_type(name), java::lang::class_of::<ResolvedTypeDeclaration>());
		}
		return SymbolReference::unsolved();
	}
	/*
	     * Returns true if the name contains 'dot' separator.
	     */
	fn is_composite_name(&self, name: &java::lang::String) -> bool { name.contains(".") }
	/*
	     * Look for member classes/interfaces of types in this compilation unit.
	     */
	fn solve_type_from_outer_most_ref(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let mut r#ref: SymbolReference<ResolvedTypeDeclaration> = null;
		let outer_most_ref: SymbolReference<ResolvedTypeDeclaration> = self.solve_type(&name.substring(0, &name.indexOf(".")));
		if outer_most_ref != null && outer_most_ref.is_solved() && java::lang::instance_of::<JavaParserClassDeclaration>(outer_most_ref.get_corresponding_declaration()) {
			r#ref = (outer_most_ref.get_corresponding_declaration() as JavaParserClassDeclaration).solve_type(&name.substring(name.indexOf(".") + 1));
		} else if outer_most_ref != null && outer_most_ref.is_solved() && java::lang::instance_of::<JavaParserInterfaceDeclaration>(outer_most_ref.get_corresponding_declaration()) {
			r#ref = (outer_most_ref.get_corresponding_declaration() as JavaParserInterfaceDeclaration).solve_type(&name.substring(name.indexOf(".") + 1));
		}
		return r#ref;
	}
	/*
	     * Look for member classes/interfaces of types defined in another compilation unit.
	     */
	fn solve_external_type_from_outer_most_ref(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let mut r#ref: SymbolReference<ResolvedTypeDeclaration> = null;
		let outer_most_ref: SymbolReference<ResolvedReferenceTypeDeclaration> = self.base.type_solver.try_to_solve_type(&name.substring(0, &name.indexOf(".")));
		if outer_most_ref != null && outer_most_ref.is_solved() && java::lang::instance_of::<JavaParserClassDeclaration>(outer_most_ref.get_corresponding_declaration()) {
			r#ref = (outer_most_ref.get_corresponding_declaration() as JavaParserClassDeclaration).get_context().solve_type(&name.substring(name.indexOf(".") + 1));
		} else if outer_most_ref != null && outer_most_ref.is_solved() && java::lang::instance_of::<JavaParserInterfaceDeclaration>(outer_most_ref.get_corresponding_declaration()) {
			r#ref = (outer_most_ref.get_corresponding_declaration() as JavaParserInterfaceDeclaration).get_context().solve_type(&name.substring(name.indexOf(".") + 1));
		}
		return r#ref;
	}
	fn q_name(&self, r#type: &javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType) -> java::lang::String {
		if r#type.get_scope().isPresent() {
			return self.q_name(&r#type.get_scope().get()) + "." + r#type.get_name().get_id();
		}
		return r#type.get_name().get_id();
	}
	fn q_name(&self, r#type: &javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType) -> java::lang::String {
		if r#type.get_scope().isPresent() {
			return self.q_name(&r#type.get_scope().get()) + "." + r#type.get_name().get_id();
		}
		return r#type.get_name().get_id();
	}
	fn to_simple_name(&self, q_name: &java::lang::String) -> java::lang::String {
		let parts: [String; _] = q_name.split("\\.");
		return parts[parts.length - 1];
	}
	fn package_name(&self, q_name: &java::lang::String) -> java::lang::String {
		let last_dot: i32 = q_name.lastIndexOf('.');
		if last_dot == -1 {
			return Err(UnsupportedOperationException::new());
		}
		return q_name.substring(0, last_dot);
	}
	fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		for import_decl in self.base.wrapped_node.get_imports() {
			if import_decl.is_static() {
				if import_decl.is_asterisk() {
					let import_string: String = import_decl.get_name_as_string();
					if self.base.wrappedNode.get_package_declaration().isPresent() && self.base.wrappedNode.get_package_declaration().get().get_name().get_identifier().equals(&self.package_name(import_string)?) && self.base.wrappedNode.get_types().stream().anyMatch(|it| it.get_name().get_identifier().equals(&self.to_simple_name(import_string))) {
						// at a lower level so this will fail
						return SymbolReference::unsolved();
					}
					let r#ref: ResolvedTypeDeclaration = self.base.type_solver.solve_type(import_string)?;
					let method: SymbolReference<ResolvedMethodDeclaration> = MethodResolutionLogic::solve_method_in_type(r#ref, name, arguments_types, true)?;
					if method.is_solved() {
						return method;
					}
				} else {
					let q_name: String = import_decl.get_name_as_string();
					if q_name.equals(name) || q_name.endsWith("." + name) {
						let type_name: String = self.get_type(q_name)?;
						let r#ref: ResolvedTypeDeclaration = self.base.type_solver.solve_type(type_name)?;
						let method: SymbolReference<ResolvedMethodDeclaration> = MethodResolutionLogic::solve_method_in_type(r#ref, name, arguments_types, true)?;
						if method.is_solved() {
							return method;
						}
						return SymbolReference::unsolved();
					}
				}
			}
		}
		return SymbolReference::unsolved();
	}
	fn fields_exposed_to_child(&self, child: &javaparser_core::com::github::javaparser::ast::node::Node) -> java::util::List {
		let res: List = LinkedList::new();
		// Consider the static imports for static fields
		for import_declaration in self.base.wrapped_node.get_imports() {
			if import_declaration.is_static() {
				let type_name_as_node: Name = if import_declaration.is_asterisk() { import_declaration.get_name() } else { import_declaration.get_name().get_qualifier().get() };
				let type_name: String = type_name_as_node.as_string();
				let type_declaration: ResolvedReferenceTypeDeclaration = self.base.type_solver.solve_type(type_name)?;
				res.addAll(&type_declaration.get_all_fields().stream().filter(|f| f.is_static()).filter(|f| import_declaration.is_asterisk() || import_declaration.get_name().get_identifier().equals(&f.get_name())).collect(&Collectors::toList()));
			}
		}
		return res;
	}
	/// ///
	/// /// Private methods
	/// ///
	fn get_type(&self, q_name: &java::lang::String) -> java::lang::String {
		let index: i32 = q_name.lastIndexOf('.');
		if index == -1 {
			return Err(UnsupportedOperationException::new());
		}
		let type_name: String = q_name.substring(0, index);
		return type_name;
	}
	fn get_member(&self, q_name: &java::lang::String) -> java::lang::String {
		let index: i32 = q_name.lastIndexOf('.');
		if index == -1 {
			return Err(UnsupportedOperationException::new());
		}
		let member_name: String = q_name.substring(index + 1);
		return member_name;
	}
}

impl CompilationUnitContext {
	const DEFAULT_PACKAGE: java::lang::String = "java.lang";

	pub fn new(wrapped_node: &javaparser_core::com::github::javaparser::ast::compilation_unit::CompilationUnit, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts::compilation_unit_context::CompilationUnitContext {
		let mut self_ = CompilationUnitContext {
			base: AbstractJavaParserContext::new(wrapped_node, type_solver),
		};
		self_
	}
}

impl crate::com::github::javaparser::resolution::context::Context for CompilationUnitContext {}

static resolvedStaticImport: java::lang::ThreadLocal = ThreadLocal::withInitial(|| ArrayList::new());