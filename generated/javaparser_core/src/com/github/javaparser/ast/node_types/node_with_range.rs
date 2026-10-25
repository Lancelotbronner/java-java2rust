use crate::com::github::javaparser::Position;
use crate::com::github::javaparser::Range;
use crate::com::github::javaparser::ast::Node;
use java::util::Optional;

/// A node that has a Range, which is every Node.
pub trait NodeWithRange<N> {
	fn get_range(&self) -> /* Java */ java::util::Optional /**/;

	fn set_range(&self, range: &com::github::javaparser::range::Range) -> N;

	/// The begin position of this node in the source file.
	fn get_begin(&self) -> /* Java */ java::util::Optional /**/ {
		return self.get_range().map(|r| r.begin);
	}

	/// The end position of this node in the source file.
	fn get_end(&self) -> /* Java */ java::util::Optional /**/ {
		return self.get_range().map(|r| r.end);
	}

	/// @deprecated use {@link #containsWithinRange(Node)} instead.
	fn contains_within(&self, other: &com::github::javaparser::ast::node::Node) -> bool {
		return self.contains_within_range(other);
	}

	/// Checks whether the range of the given {@code Node} is contained within the range of this {@code NodeWithRange}.
	/// Note that any range contains itself, i.e., for any node {@code n}, we have that
	/// {@code n.containsWithinRange(n) == true}.
	/// <b>Notice:</b> This method compares two nodes based on their ranges <i>only</i>, but <i>not</i> based on the
	/// storage unit of the two nodes. Therefore, this method may return {@code true} for a node that is contained in a
	/// different file than this {@code NodeWithRange}. You may wish to use {@link Node#isAncestorOf(Node)} instead.
	/// @param other the node whose range should be compared with this node's range.
	/// @return {@code true} if the given node's range is contained within this node's range, and {@code false}
	/// otherwise.
	fn contains_within_range(&self, other: &com::github::javaparser::ast::node::Node) -> bool {
		if self.has_range() && other.has_range() {
			return self.get_range().get().contains(&other.get_range().get());
		}
		return false;
	}

	/*
	     * Returns true if the node has a range
	     */
	fn has_range(&self) -> bool {
		return self.get_range().isPresent();
	}
}