use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::observer::Observable;
use java::util::Optional;
use java::util::function::Predicate;

/// An object that can have a parent node.
pub trait HasParentNode: com::github::javaparser::ast::observer::observable::Observable<T> {
	/// Returns true if the parent has a parent
	fn has_parent_node(&self) -> bool {
		return self.get_parent_node().isPresent();
	}

	/// Returns the parent node, or {@code Optional.empty} if no parent is set.
	fn get_parent_node(&self) -> /* Java */ java::util::Optional /**/;

	/// Sets the parent node.
	/// @param parentNode the parent node, or {@code null} to set no parent.
	/// @return {@code this}
	fn set_parent_node(&self, parent_node: &com::github::javaparser::ast::node::Node) -> T;

	/// Returns the parent node from the perspective of the children of this node.
	/// <p>
	/// That is, this method returns {@code this} for everything except {@code NodeList}. A {@code NodeList} returns its
	/// parent node instead. This is because a {@code NodeList} sets the parent of all its children to its own parent
	/// node (see {@link com.github.javaparser.ast.NodeList} for details).
	fn get_parent_node_for_children(&self) -> com::github::javaparser::ast::node::Node;

	/// Walks the parents of this node and returns the first node of type {@code type}, or {@code empty()} if none is
	/// found. The given type may also be an interface type, such as one of the {@code NodeWith...} interface types.
	fn find_ancestor<N>(&self, types: &[/* Java */ java::lang::Class /**/]) -> /* Java */ java::util::Optional /**/ {
		return self.find_ancestor(|x| true, types);
	}

	/// Walks the parents of this node and returns the first node of type {@code type} that matches {@code predicate}, or
	/// {@code empty()} if none is found. The given type may also be an interface type, such as one of the
	/// {@code NodeWith...} interface types.
	/// @deprecated
	/// This method is no longer acceptable to find ancestor.
	/// <p> Use {@link findAncestor(Predicate, Class)} instead.
	fn find_ancestor<N>(&self, type_: &/* Java */ java::lang::Class /**/, predicate: &/* Java */ java::util::function::Predicate /**/) -> /* Java */ java::util::Optional /**/ {
		return self.find_ancestor(predicate, type_);
	}

	/// Walks the parents of this node and returns the first node that matches one of types {@code types}, or
	/// {@code empty()} if none is found. The given type may also be an interface type, such as one of the
	/// {@code NodeWith...} interface types.
	/// @param <N>
	fn find_ancestor<N>(&self, predicate: &/* Java */ java::util::function::Predicate /**/, types: &[/* Java */ java::lang::Class /**/]) -> /* Java */ java::util::Optional /**/ {
		if !self.has_parent_node() {
			return Optional::empty();
		}
		let parent: Node = self.get_parent_node().get();
		for type_ in types {
			if type_.isAssignableFrom(&parent.getClass()) && predicate.test(&type_.cast(parent)) {
				return Optional::of(&type_.cast(parent));
			}
		}
		return parent.find_ancestor(predicate, types);
	}

	/// Determines whether this {@code HasParentNode} node is a descendant of the given node. A node is <i>not</i> a
	/// descendant of itself.
	/// @param ancestor the node for which to determine whether it has this node as an ancestor.
	/// @return {@code true} if this node is a descendant of the given node, and {@code false} otherwise.
	/// @see Node#isAncestorOf(Node)
	fn is_descendant_of(&self, ancestor: &com::github::javaparser::ast::node::Node) -> bool {
		return .find_ancestor(|n| n == ancestor, Node.class).is_present();
	}
}