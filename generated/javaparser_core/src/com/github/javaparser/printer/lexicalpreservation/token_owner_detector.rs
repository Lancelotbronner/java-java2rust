use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration;
use crate::com::github::javaparser::ast::r#type::r#type::Type;
use java::util::Arrays;
use java::util::List;
use java::util::Optional;

/// Detects which node actually owns the tokens for a given node in the AST.
/// <p>This utility is essential for the LexicalPreservingPrinter because the token
/// assignment algorithm assigns tokens based on position in the source code, not
/// necessarily to the logical AST node.
/// <p><b>Core Problem:</b> In JavaParser's AST, child nodes may appear in the source
/// code <i>before</i> their parent node's position. The LPP assigns tokens to the
/// <i>nearest enclosing node</i> whose range includes the token's position.
/// <p><b>Example:</b> In {@code Set<Pair<String, String>> x;}, the tokens for
/// {@code Pair<String, String>} are assigned to {@code VariableDeclarationExpr},
/// not to the {@code Pair} type node. When replacing {@code Pair}, the LPP needs
/// to know to regenerate {@code VariableDeclarationExpr}.
/// <p><b>Implementation:</b> Uses the Strategy pattern with multiple detection
/// strategies, each handling a specific category of nodes (Types, Annotations,
/// Modifiers, etc.). Strategies are tried in priority order.
/// @since 3.28.0
struct TokenOwnerDetector;

impl TokenOwnerDetector {
	/// Finds the node that owns the tokens for the given node.
	/// <p>Algorithm:
	/// <ol>
	/// <li>Try each detection strategy in priority order</li>
	/// <li>Return the first non-null owner found</li>
	/// <li>If no strategy applies, the node owns its own tokens</li>
	/// </ol>
	/// @param node the node to find the token owner for
	/// @return the node that owns the tokens, never null
	/// @throws IllegalArgumentException if node is null
	fn find_token_owner(node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::ast::node::Node {
		if node == null {
			return Err(IllegalArgumentException::new("node cannot be null"));
		}
		// Try each strategy in order
		for strategy in crate::com::github::javaparser::printer::lexicalpreservation::token_owner_detector::STRATEGIES {
			let owner: Optional = strategy.detect(node);
			if owner.isPresent() && owner.get() != node {
				return owner.get();
			}
		}
		// Default: node owns its own tokens
		return node;
	}

	/// Determines if token owner regeneration is needed after a node replacement.
	/// <p><b>Context:</b> When a node is replaced in the AST (e.g., replacing {@code Pair}
	/// with {@code SimpleImmutableEntry} in Issue #3365), the LexicalPreservingPrinter's
	/// Observer notifies the change. However, the LPP only regenerates the NodeText for
	/// the immediate parent of the replaced node by default.
	/// <p><b>Problem:</b> If the tokens for the replaced node are actually owned by an
	/// ancestor further up the tree (as detected by {@link #findTokenOwner(Node)}), the
	/// LPP won't regenerate the correct NodeText, resulting in the change not appearing
	/// in the output.
	/// <p><b>Example where regeneration is needed:</b>
	/// <pre>{@code
	/// Set<Pair<String, String>> x;
	/// // When replacing Pair type:
	/// // - parent: TypeArguments (immediate parent of Pair)
	/// // - tokenOwner: VariableDeclarationExpr (owns the tokens)
	/// // - replacedNode: ClassOrInterfaceType (Pair)
	/// // Result: needsRegeneration = true (tokenOwner != parent)
	/// }</pre>
	/// <p><b>Example where regeneration is NOT needed:</b>
	/// <pre>{@code
	/// x = 5;
	/// // When replacing the literal 5:
	/// // - parent: AssignExpr (immediate parent of literal)
	/// // - tokenOwner: AssignExpr (same as parent)
	/// // - replacedNode: IntegerLiteralExpr (5)
	/// // Result: needsRegeneration = false (normal LPP handling works)
	/// }</pre>
	/// <p><b>Decision criteria:</b>
	/// <ol>
	/// <li>If tokenOwner == parent: No regeneration needed (normal path)</li>
	/// <li>If replacedNode is a Type: Regeneration needed (Issue #3365 case)</li>
	/// <li>If replacedNode is inside a Type: Regeneration needed (nested case)</li>
	/// <li>Otherwise: No regeneration needed</li>
	/// </ol>
	/// @param parent the immediate parent of the replaced node (where LPP would normally regenerate)
	/// @param tokenOwner the actual owner of the tokens (as detected by findTokenOwner)
	/// @param replacedNode the node being replaced in the AST
	/// @return true if the tokenOwner's NodeText should be regenerated, false if normal LPP handling is sufficient
	fn needs_regeneration(parent: &crate::com::github::javaparser::ast::node::Node, token_owner: &crate::com::github::javaparser::ast::node::Node, replaced_node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		// Example: x = 5; → replacing 5 in AssignExpr
		if token_owner.equals(parent) {
			return false;
		}
		// WORKAROUND: Multiple variable declarations share same type
		if java::lang::instance_of::<FieldDeclaration>(token_owner) {
			let field: FieldDeclaration = token_owner as FieldDeclaration;
			if field.get_variables().size() > 1 {
				// Let LPP handle it normally
				return false;
			}
		}
		// Example: Set<Pair<...>> x; → replacing Pair type
		if java::lang::instance_of::<Type>(replaced_node) {
			return true;
		}
		// Case 3: Replaced node is contained within a Type
		// This handles nested cases where a node inside a type (e.g., type arguments) is replaced.
		// We walk up from the replaced node to the parent, checking if we pass through a Type node.
		// Example: Set<Pair<String, String>> → replacing "String" inside Pair's type arguments
		let mut current: Node = replaced_node.get_parent_node().orElse(null);
		while current != null && current != parent {
			if java::lang::instance_of::<Type>(current) {
				// Found a Type node in the ancestry chain → regeneration needed
				return true;
			}
			current = current.get_parent_node().orElse(null);
		}
		// If this causes issues, we can add more cases (annotations, modifiers, etc.)
		return false;
	}
}

static STRATEGIES: java::util::List = Arrays::asList(TypeOwnerStrategy::new());

/// Strategy interface for detecting token owners.
/// <p>Each strategy implementation checks if it applies to the given node,
/// then searches for the token owner by walking up the AST.
trait DetectionStrategy {
	/// Attempts to find the token owner for the given node.
	/// @param node the node to analyze
	/// @return the token owner if this strategy applies, empty otherwise
	fn detect(&self, node: &crate::com::github::javaparser::ast::node::Node) -> java::util::Optional;
}