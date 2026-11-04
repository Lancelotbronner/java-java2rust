use crate::com::github::javaparser::ast::Node;
use java::util::ArrayList;
use java::util::LinkedList;
use java::util::Queue;

/// Iterate over all the nodes in (a part of) the AST. In contrast to the visit methods in Node, these methods are
/// implemented in a simple recursive way which should be more efficient. A disadvantage is that they cannot be quit in
/// the middle of their traversal.
pub struct TreeVisitor;

impl TreeVisitor {
	pub fn visit_leaves_first(&self, node: &crate::com::github::javaparser::ast::node::Node) {
		for child in node.get_child_nodes() {
			self.visit_leaves_first(child);
		}
		self.process(node);
	}

	/// Performs a pre-order node traversal starting with a given node. When each node is visited, {@link #process(Node)}
	/// is called for further processing.
	/// @param node The node at which the traversal begins.
	/// @see <a href="https://en.wikipedia.org/wiki/Depth-first_search#Vertex_orderings">Pre-order traversal</a>
	pub fn visit_pre_order(&self, node: &crate::com::github::javaparser::ast::node::Node) {
		self.process(node);
		ArrayList::new(&node.get_child_nodes()).forEach(self::visitPreOrder);
	}

	/// Performs a post-order node traversal starting with a given node. When each node is visited, {@link
	/// #process(Node)} is called for further processing.
	/// @param node The node at which the traversal begins.
	/// @see <a href="https://en.wikipedia.org/wiki/Depth-first_search#Vertex_orderings">Post-order traversal</a>
	pub fn visit_post_order(&self, node: &crate::com::github::javaparser::ast::node::Node) {
		ArrayList::new(&node.get_child_nodes()).forEach(self::visitPostOrder);
		self.process(node);
	}

	/// https://en.wikipedia.org/wiki/Breadth-first_search
	/// @param node the start node, and the first one that is passed to process(node).
	pub fn visit_breadth_first(&self, node: &crate::com::github::javaparser::ast::node::Node) {
		/* final */ let queue: Queue<Node> = LinkedList::new();
		queue.offer(node);
		while queue.size() > 0 {
			/* final */ let head: Node = queue.peek();
			for child in head.get_child_nodes() {
				queue.offer(child);
			}
			self.process(&queue.poll());
		}
	}

	/// Process the given node.
	/// @param node The current node to process.
	pub fn process(&self, node: &crate::com::github::javaparser::ast::node::Node) {}

	/// Performs a simple traversal over all nodes that have the passed node as their parent.
	pub fn visit_direct_children(&self, node: &crate::com::github::javaparser::ast::node::Node) {
		ArrayList::new(&node.get_child_nodes()).forEach(self::process);
	}
}