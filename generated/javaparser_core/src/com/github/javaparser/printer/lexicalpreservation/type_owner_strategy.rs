use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::body;
use crate::com::github::javaparser::ast::expr;
use crate::com::github::javaparser::ast::stmt::ExplicitConstructorInvocationStmt;
use crate::com::github::javaparser::ast::stmt::ExpressionStmt;
use crate::com::github::javaparser::ast::r#type::Type;
use crate::com::github::javaparser::utils::Optionals;
use java::util::List;
use java::util::Optional;

/// Strategy for detecting token owners of Type nodes and their children.
/// <p>This is the most complex strategy because types appear in many contexts:
/// <ul>
/// <li>Variable declarations (local, field)</li>
/// <li>Method return types</li>
/// <li>Parameters</li>
/// <li>Extends/implements clauses</li>
/// <li>Cast expressions</li>
/// <li>Instanceof expressions</li>
/// <li>Type parameters and bounds</li>
/// </ul>
/// <p>This strategy is critical for fixing Issue #3365 where nested generic types
/// (e.g., {@code Set<Pair<String, String>>}) were not properly updated by the LPP.
struct TypeOwnerStrategy;

impl TypeOwnerStrategy {
	pub fn detect(&self, node: &crate::com::github::javaparser::ast::node::Node) -> java::util::Optional {
		// Check if this strategy applies
		let r#type: Type = self.find_type_node(node);
		if r#type == null {
			return Optional::empty();
		}
		// Find the owner
		let owner: Node = self.find_type_owner(r#type);
		return Optional::ofNullable(owner);
	}

	/// Finds the Type node for the given node.
	/// Returns the node itself if it's a Type, or searches ancestors.
	/// @param node the node to analyze
	/// @return the Type node, or null if not found or not in a type context
	fn find_type_node(&self, node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::ast::r#type::r#type::Type {
		if node instanceof Type {
			return node as Type;
		}
		// Search ancestors, but stop at boundaries
		let mut current: Node = node;
		while current != null {
			if current instanceof Type {
				return current as Type;
			}
			// Stop at boundaries that indicate we're not in a type context
			if current instanceof BodyDeclaration || current instanceof ExpressionStmt {
				unimplemented!();
			}
			current = current.get_parent_node().orElse(null);
		}
		unimplemented!();
	}

	/// Finds the declaration that owns the tokens for the given type.
	/// <p>Algorithm: Walk up the AST from the type, checking each parent
	/// against known contexts where types appear. Return the first matching
	/// declaration.
	/// @param type the type node (never null)
	/// @return the token owner, or the type itself if no owner found
	fn find_type_owner(&self, r#type: &crate::com::github::javaparser::ast::r#type::r#type::Type) -> crate::com::github::javaparser::ast::node::Node {
		let mut current: Node = r#type;
		while current != null {
			let parent: Node = current.get_parent_node().orElse(null);
			if parent == null {
				break;
			}
			/* final */ let current_node: Node = current;
			// Check each context using Optional chaining for clean code
			let owner: Optional<Node> = Optionals::or(|| self.check_variable_context(parent, current_node), || self.check_parameter_context(parent, current_node), || self.check_method_context(parent, current_node), || self.check_class_context(parent, current_node), || self.check_expression_context(parent, current_node), || self.check_statement_context(parent, current_node));
			if owner.isPresent() {
				return owner.get();
			}
			current = parent;
		}
		// Fallback: type owns its own tokens
		return r#type;
	}

	// ========================================================================
	// CONTEXT CHECKERS
	// Each method checks if the parent is a specific context that owns tokens
	// ========================================================================
	/// Checks variable declaration contexts: local variables, fields, enum constants.
	/// @param parent the potential owner
	/// @param current the current node in the walk
	/// @return the owner if this context applies
	fn check_variable_context(&self, parent: &crate::com::github::javaparser::ast::node::Node, current: &crate::com::github::javaparser::ast::node::Node) -> java::util::Optional {
		// Local variable declaration
		if parent instanceof VariableDeclarationExpr {
			return Optional::of(parent);
		}
		// Field declaration
		if parent instanceof FieldDeclaration {
			return Optional::of(parent);
		}
		// Enum constant declaration
		if parent instanceof EnumConstantDeclaration {
			return Optional::of(parent);
		}
		return Optional::empty();
	}

	/// Checks parameter contexts: method parameters, receiver parameters.
	/// @param parent the potential owner
	/// @param current the current node in the walk
	/// @return the owner if this context applies
	fn check_parameter_context(&self, parent: &crate::com::github::javaparser::ast::node::Node, current: &crate::com::github::javaparser::ast::node::Node) -> java::util::Optional {
		// Method/constructor parameter
		if parent instanceof Parameter {
			return Optional::of(parent);
		}
		// Receiver parameter (e.g., void method(MyClass MyClass.this))
		if parent instanceof ReceiverParameter {
			return Optional::of(parent);
		}
		return Optional::empty();
	}

	/// Checks method/constructor contexts: return types, constructor declarations.
	/// @param parent the potential owner
	/// @param current the current node in the walk
	/// @return the owner if this context applies
	fn check_method_context(&self, parent: &crate::com::github::javaparser::ast::node::Node, current: &crate::com::github::javaparser::ast::node::Node) -> java::util::Optional {
		// Method return type
		if parent instanceof MethodDeclaration {
			let method: MethodDeclaration = parent as MethodDeclaration;
			// Verify that current is actually the return type (not a parameter type)
			if current.equals(&method.get_type()) || self.is_ancestor_of(&method.get_type(), current) {
				return Optional::of(parent);
			}
		}
		// Annotation member declaration
		if parent instanceof AnnotationMemberDeclaration {
			let member: AnnotationMemberDeclaration = parent as AnnotationMemberDeclaration;
			if current.equals(&member.get_type()) || self.is_ancestor_of(&member.get_type(), current) {
				return Optional::of(parent);
			}
		}
		// Constructor declaration
		if parent instanceof ConstructorDeclaration {
			return Optional::of(parent);
		}
		return Optional::empty();
	}

	/// Checks class/interface contexts: extends, implements, permits clauses.
	/// @param parent the potential owner
	/// @param current the current node in the walk
	/// @return the owner if this context applies
	fn check_class_context(&self, parent: &crate::com::github::javaparser::ast::node::Node, current: &crate::com::github::javaparser::ast::node::Node) -> java::util::Optional {
		// Class or interface declaration
		if parent instanceof ClassOrInterfaceDeclaration {
			let class_decl: ClassOrInterfaceDeclaration = parent as ClassOrInterfaceDeclaration;
			// Check extends clause
			if self.is_in_type_list(&class_decl.get_extended_types(), current) {
				return Optional::of(parent);
			}
			// Check implements clause
			if self.is_in_type_list(&class_decl.get_implemented_types(), current) {
				return Optional::of(parent);
			}
			// Check permits clause (sealed classes - Java 17+)
			if self.is_in_type_list(&class_decl.get_permitted_types(), current) {
				return Optional::of(parent);
			}
		}
		// Record declaration (Java 14+)
		if parent instanceof RecordDeclaration {
			let record_decl: RecordDeclaration = parent as RecordDeclaration;
			// Check implements clause
			if self.is_in_type_list(&record_decl.get_implemented_types(), current) {
				return Optional::of(parent);
			}
		}
		// Enum declaration
		if parent instanceof EnumDeclaration {
			let enum_decl: EnumDeclaration = parent as EnumDeclaration;
			// Check implements clause
			if self.is_in_type_list(&enum_decl.get_implemented_types(), current) {
				return Optional::of(parent);
			}
		}
		return Optional::empty();
	}

	/// Checks expression contexts: cast, instanceof, record pattern.
	/// @param parent the potential owner
	/// @param current the current node in the walk
	/// @return the owner if this context applies
	fn check_expression_context(&self, parent: &crate::com::github::javaparser::ast::node::Node, current: &crate::com::github::javaparser::ast::node::Node) -> java::util::Optional {
		// Cast expression: (String) obj
		if parent instanceof CastExpr {
			let cast: CastExpr = parent as CastExpr;
			// Verify current is the cast type
			if current.equals(&cast.get_type()) || self.is_ancestor_of(&cast.get_type(), current) {
				// The cast expression itself owns the type tokens
				return Optional::of(parent);
			}
		}
		// Instanceof expression: obj instanceof String
		if parent instanceof InstanceOfExpr {
			let instance_of: InstanceOfExpr = parent as InstanceOfExpr;
			// Verify current is the type being checked
			if current.equals(&instance_of.get_type()) || self.is_ancestor_of(&instance_of.get_type(), current) {
				// The instanceof expression owns the type tokens
				return Optional::of(parent);
			}
		}
		// Record pattern expression
		if parent instanceof RecordPatternExpr {
			let pattern: RecordPatternExpr = parent as RecordPatternExpr;
			if current.equals(&pattern.get_type()?) || self.is_ancestor_of(&pattern.get_type()?, current) {
				return Optional::of(parent);
			}
		}
		return Optional::empty();
	}

	/// Checks statement contexts: explicit constructor invocations.
	/// @param parent the potential owner
	/// @param current the current node in the walk
	/// @return the owner if this context applies
	fn check_statement_context(&self, parent: &crate::com::github::javaparser::ast::node::Node, current: &crate::com::github::javaparser::ast::node::Node) -> java::util::Optional {
		// Explicit constructor invocation: this(...), super(...)
		if parent instanceof ExplicitConstructorInvocationStmt {
			return Optional::of(parent);
		}
		return Optional::empty();
	}

	// ========================================================================
	// UTILITY METHODS
	// ========================================================================
	/// Checks if a node is contained in a list of types (extends, implements, permits).
	/// @param types the list of types to check
	/// @param node the node to search for
	/// @return true if node is in the list or is a descendant of a type in the list
	fn is_in_type_list(&self, types: &java::util::List, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		for r#type in types {
			if r#type.equals(node) || self.is_ancestor_of(r#type, node) {
				return true;
			}
		}
		return false;
	}

	/// Checks if potentialAncestor is actually an ancestor of node.
	/// @param potentialAncestor the potential ancestor
	/// @param node the node to check
	/// @return true if potentialAncestor is an ancestor of node
	fn is_ancestor_of(&self, potential_ancestor: &crate::com::github::javaparser::ast::node::Node, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		let mut current: Node = node.get_parent_node().orElse(null);
		while current != null {
			if current.equals(potential_ancestor) {
				return true;
			}
			current = current.get_parent_node().orElse(null);
		}
		return false;
	}
}

impl DetectionStrategy for TypeOwnerStrategy {}