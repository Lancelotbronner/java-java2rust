use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::body::Parameter;
use crate::com::github::javaparser::ast::body::VariableDeclarator;
use crate::com::github::javaparser::ast::expr::TypePatternExpr;
use crate::com::github::javaparser::quality::Nullable;
use crate::com::github::javaparser::resolution::declarations;
use crate::com::github::javaparser::resolution::model::SymbolReference;
use crate::com::github::javaparser::resolution::model::Value;
use crate::com::github::javaparser::resolution::types::ResolvedType;
use java::util::Collections;
use java::util::List;
use java::util::Optional;

/// Context is very similar to scope.
/// In the context we look for solving symbols.
/// @author Federico Tomassetti
pub trait Context {
	/// Returns the node wrapped in the context
	fn get_wrapped_node<N>(&self) -> N;

	/// @return The parent context, if there is one. For example, a method exists within a compilation unit.
	fn get_parent(&self) -> /* Java */ java::util::Optional /**/;

	/* Type resolution */
	/// Default to no generics available in this context, delegating solving to the parent context.
	/// Contexts which have generics available to it will override this method.
	/// For example class and method declarations, and method calls.
	/// @param name For example, solving {@code T} within {@code class Foo<T> {}} or
	/// @return The resolved generic type, if found.
	fn solve_generic_type(&self, name: String) -> /* Java */ java::util::Optional /**/ {
		// Default to solving within the parent context.
		return self.solve_generic_type_in_parent_context(name);
	}

	fn solve_generic_type_in_parent_context(&self, name: String) -> /* Java */ java::util::Optional /**/ {
		let optional_parent_context: Optional<Context> = self.get_parent();
		if !optional_parent_context.isPresent() {
			return Optional::empty();
		}
		// Delegate solving to the parent context.
		return optional_parent_context.get().solve_generic_type(name);
	}

	/// Default to being unable to solve any reference in this context, delegating solving to the parent context.
	/// Contexts which exist as the "parent" of a resolvable type will override this method.
	/// For example, a compilation unit can contain classes. A class declaration can also contain types (e.g. a subclass).
	/// @param name For example, solving {@code List} or {@code java.util.List}.
	/// @return The declaration associated with the given type name.
	/// @deprecated Consider using method {@link #solveType(String, List)} that also consider the type arguments.
	/// If you want to keep to use the new function, but keep the same behavior consider passing type
	/// arguments as {@code null}.
	fn solve_type(&self, name: String) -> com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return self.solve_type(name, null);
	}

	/// Method used to solve a name with an expected list of type arguments.
	/// <br>
	/// This method differs from {@link Context#solveType(String)} by taking the type arguments in consideration.
	/// For example, lets imagine that we have a project containing the following classes:
	/// <ul>
	/// <li>com/example/Alpha.java</li>
	/// <li>com/example/Beta.java</li>
	/// </ul>
	/// Where Alpha creates a inner interface called CustomInterface and Beta implements Alpha.CustomInterface and
	/// also declares a inner interface called CustomInterface with type arguments. Using this method we can
	/// specify which type arguments we are expecting and will be resolved with the type matching that declaration.
	/// @param name          The name to be solved.
	/// @param typeArguments The list of expected type arguments.
	/// @return The declaration associated with the given type name.
	fn solve_type(&self, name: String, type_arguments: Vec<com::github::javaparser::resolution::types::resolved_type::ResolvedType>) -> com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		// Default to solving within the parent context.
		return self.solve_type_in_parent_context(name, type_arguments);
	}

	/// Solve a name in the parent context.
	/// @param name The name to be solved.
	/// @return The declaration associated with the given type name.
	/// @deprecated Consider using method {@link #solveTypeInParentContext(String, List)} that also consider the type arguments.
	/// If you want to keep to use the new function, but keep the same behavior consider passing type
	/// arguments as {@code null}.
	fn solve_type_in_parent_context(&self, name: String) -> com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return self.solve_type_in_parent_context(name, null);
	}

	/// Solve a name with type arguments in the parent context.
	/// @param name          The name to be solved.
	/// @param typeArguments The list of expected type arguments.
	/// @return The declaration associated with the given type name.
	fn solve_type_in_parent_context(&self, name: String, type_arguments: Vec<com::github::javaparser::resolution::types::resolved_type::ResolvedType>) -> com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let optional_parent_context: Optional<Context> = self.get_parent();
		if !optional_parent_context.isPresent() {
			return SymbolReference::unsolved();
		}
		// Delegate solving to the parent context.
		return optional_parent_context.get().solve_type(name, type_arguments);
	}

	/* Symbol resolution */
	/// Used where a symbol is being used (e.g. solving {@code x} when used as an argument {@code doubleThis(x)}, or calculation {@code return x * 2;}).
	/// @param name the variable / reference / identifier used.
	/// @return // FIXME: Better documentation on how this is different to solveSymbolAsValue()
	fn solve_symbol(&self, name: String) -> com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		// Default to solving within the parent context.
		return self.solve_symbol_in_parent_context(name);
	}

	fn solve_symbol_in_parent_context(&self, name: String) -> com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let optional_parent_context: Optional<Context> = self.get_parent();
		if !optional_parent_context.isPresent() {
			return SymbolReference::unsolved();
		}
		// Delegate solving to the parent context.
		return optional_parent_context.get().solve_symbol(name);
	}

	/// Used where a symbol is being used (e.g. solving {@code x} when used as an argument {@code doubleThis(x)}, or calculation {@code return x * 2;}).
	/// @param name the variable / reference / identifier used.
	/// @return // FIXME: Better documentation on how this is different to solveSymbol()
	fn solve_symbol_as_value(&self, name: String) -> /* Java */ java::util::Optional /**/ {
		let ref_: SymbolReference<? extends ResolvedValueDeclaration> = self.solve_symbol(name);
		if !ref_.is_solved() {
			return Optional::empty();
		}
		return Optional::of(&Value::from(&ref_.get_corresponding_declaration()));
	}

	fn solve_symbol_as_value_in_parent_context(&self, name: String) -> /* Java */ java::util::Optional /**/ {
		let ref_: SymbolReference<? extends ResolvedValueDeclaration> = self.solve_symbol_in_parent_context(name);
		if !ref_.is_solved() {
			return Optional::empty();
		}
		return Optional::of(&Value::from(&ref_.get_corresponding_declaration()));
	}

	/// The fields that are declared and in this immediate context made visible to a given child.
	/// This list could include values which are shadowed.
	fn fields_exposed_to_child(&self, child: &com::github::javaparser::ast::node::Node) -> Vec<com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration> {
		return Collections::emptyList();
	}

	/// The local variables that are declared in this immediate context and made visible to a given child.
	/// This list could include values which are shadowed.
	fn local_variables_exposed_to_child(&self, child: &com::github::javaparser::ast::node::Node) -> Vec<com::github::javaparser::ast::body::variable_declarator::VariableDeclarator> {
		return Collections::emptyList();
	}

	/// The parameters that are declared in this immediate context and made visible to a given child.
	/// This list could include values which are shadowed.
	fn parameters_exposed_to_child(&self, child: &com::github::javaparser::ast::node::Node) -> Vec<com::github::javaparser::ast::body::parameter::Parameter> {
		return Collections::emptyList();
	}

	/// The pattern expressions that are declared in this immediate context and made visible to a given child.
	/// This list could include values which are shadowed.
	fn type_pattern_exprs_exposed_to_child(&self, child: &com::github::javaparser::ast::node::Node) -> Vec<com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr> {
		return Collections::emptyList();
	}

	fn type_pattern_exprs_exposed_from_children(&self) -> Vec<com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr> {
		return Collections::emptyList();
	}

	fn negated_type_pattern_exprs_exposed_from_children(&self) -> Vec<com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr> {
		return Collections::emptyList();
	}

	/// Aim to resolve the given name by looking for a variable matching it.
	/// <p>
	/// To do it consider local variables that are visible in a certain scope as defined in JLS 6.3. Scope of a
	/// Declaration.
	/// <p>
	/// 1. The scope of a local variable declaration in a block (§14.4) is the rest of the block in which the
	/// declaration
	/// appears, starting with its own initializer and including any further declarators to the right in the local
	/// variable declaration statement.
	/// <p>
	/// 2. The scope of a local variable declared in the ForInit part of a basic for statement (§14.14.1) includes all
	/// of the following:
	/// 2.1 Its own initializer
	/// 2.2 Any further declarators to the right in the ForInit part of the for statement
	/// 2.3 The Expression and ForUpdate parts of the for statement
	/// 2.4 The contained Statement
	/// <p>
	/// 3. The scope of a local variable declared in the FormalParameter part of an enhanced for statement (§14.14.2) is
	/// the contained Statement.
	/// 4. The scope of a parameter of an exception handler that is declared in a catch clause of a try statement
	/// (§14.20) is the entire block associated with the catch.
	/// <p>
	/// 5. The scope of a variable declared in the ResourceSpecification of a try-with-resources statement (§14.20.3) is
	/// from the declaration rightward over the remainder of the ResourceSpecification and the entire try block
	/// associated with the try-with-resources statement.
	fn local_variable_declaration_in_scope(&self, name: String) -> /* Java */ java::util::Optional /**/ {
		if !self.get_parent().isPresent() {
			return Optional::empty();
		}
		// First check if the variable is directly declared within this context.
		let wrapped_node: Node = self.get_wrapped_node();
		let parent_context: Context = self.get_parent().get();
		let local_resolution_results: Optional<VariableDeclarator> = parent_context.local_variables_exposed_to_child(wrapped_node).stream().filter(|vd| vd.get_name_as_string().equals(name)).findFirst();
		if local_resolution_results.isPresent() {
			return local_resolution_results;
		}
		// If we don't find the variable locally, escalate up the scope hierarchy to see if it is declared there.
		return parent_context.local_variable_declaration_in_scope(name);
	}

	fn parameter_declaration_in_scope(&self, name: String) -> /* Java */ java::util::Optional /**/ {
		if !self.get_parent().isPresent() {
			return Optional::empty();
		}
		// First check if the parameter is directly declared within this context.
		let wrapped_node: Node = self.get_wrapped_node();
		let parent_context: Context = self.get_parent().get();
		let local_resolution_results: Optional<Parameter> = parent_context.parameters_exposed_to_child(wrapped_node).stream().filter(|vd| vd.get_name_as_string().equals(name)).findFirst();
		if local_resolution_results.isPresent() {
			return local_resolution_results;
		}
		// If we don't find the parameter locally, escalate up the scope hierarchy to see if it is declared there.
		return parent_context.parameter_declaration_in_scope(name);
	}

	/// With respect to solving, the AST "parent" of a block statement is not necessarily the same as the scope parent.
	/// <br>Example:
	/// <br>
	/// <pre>{@code
	/// public String x() {
	/// if(x) {
	/// // Parent node: the block attached to the method declaration
	/// // Scope-parent: the block attached to the method declaration
	/// } else if {
	/// // Parent node: the if
	/// // Scope-parent: the block attached to the method declaration
	/// } else {
	/// // Parent node: the elseif
	/// // Scope-parent: the block attached to the method declaration
	/// }
	/// }
	/// }</pre>
	fn type_pattern_expr_in_scope(&self, name: String) -> /* Java */ java::util::Optional /**/ {
		if !self.get_parent().isPresent() {
			return Optional::empty();
		}
		let parent_context: Context = self.get_parent().get();
		// FIXME: "scroll backwards" from the wrapped node
		// FIXME: If there are multiple patterns, throw an error?
		// First check if the pattern is directly declared within this context.
		let wrapped_node: Node = self.get_wrapped_node();
		let local_resolution_results: Optional<TypePatternExpr> = parent_context.type_pattern_exprs_exposed_to_child(wrapped_node).stream().filter(|vd| vd.get_name_as_string().equals(name)).findFirst();
		if local_resolution_results.isPresent() {
			return local_resolution_results;
		}
		// If we don't find the parameter locally, escalate up the scope hierarchy to see if it is declared there.
		return parent_context.type_pattern_expr_in_scope(name);
	}

	fn field_declaration_in_scope(&self, name: String) -> /* Java */ java::util::Optional /**/ {
		if !self.get_parent().isPresent() {
			return Optional::empty();
		}
		let parent_context: Context = self.get_parent().get();
		// First check if the parameter is directly declared within this context.
		let wrapped_node: Node = self.get_wrapped_node();
		let local_resolution_results: Optional<ResolvedFieldDeclaration> = parent_context.fields_exposed_to_child(wrapped_node).stream().filter(|vd| vd.get_name().equals(name)).findFirst();
		if local_resolution_results.isPresent() {
			return local_resolution_results;
		}
		// If we don't find the field locally, escalate up the scope hierarchy to see if it is declared there.
		return parent_context.field_declaration_in_scope(name);
	}

	/* Constructor resolution */
	/// We find the method declaration which is the best match for the given name and list of typeParametersValues.
	fn solve_constructor(&self, arguments_types: Vec<com::github::javaparser::resolution::types::resolved_type::ResolvedType>) -> com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		return Err(IllegalArgumentException::new("Constructor resolution is available only on Class Context"));
	}

	/* Methods resolution */
	/// We find the method declaration which is the best match for the given name and list of typeParametersValues.
	fn solve_method(&self, name: String, arguments_types: Vec<com::github::javaparser::resolution::types::resolved_type::ResolvedType>, static_only: bool) -> com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		// Default to solving within the parent context.
		return self.solve_method_in_parent_context(name, arguments_types, static_only);
	}

	fn solve_method_in_parent_context(&self, name: String, arguments_types: Vec<com::github::javaparser::resolution::types::resolved_type::ResolvedType>, static_only: bool) -> com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let optional_parent_context: Optional<Context> = self.get_parent();
		if !optional_parent_context.isPresent() {
			return SymbolReference::unsolved();
		}
		// Delegate solving to the parent context.
		return optional_parent_context.get().solve_method(name, arguments_types, static_only);
	}

	/// Similar to solveMethod but we return a MethodUsage.
	/// A MethodUsage corresponds to a MethodDeclaration plus the resolved type variables.
	fn solve_method_as_usage(&self, name: String, arguments_types: Vec<com::github::javaparser::resolution::types::resolved_type::ResolvedType>) -> /* Java */ java::util::Optional /**/;
}