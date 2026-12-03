use crate::org::apache::commons::lang3::boolean_utils::BooleanUtils;

/// Utility methods focusing on inheritance.
/// @since 3.2
pub struct InheritanceUtils;

impl InheritanceUtils {
	/// Returns the number of inheritance hops between two classes.
	/// @param child the child class, may be {@code null}
	/// @param parent the parent class, may be {@code null}
	/// @return the number of generations between the child and parent; 0 if the same class;
	/// -1 if the classes are not related as child and parent (includes where either class is null)
	/// @since 3.2
	pub fn distance(child: &java::lang::Class, parent: &java::lang::Class) -> i32 {
		if child == null || parent == null {
			return -1;
		}
		if child.equals(parent) {
			return 0;
		}
		/* final */ let c_parent: Class = child.getSuperclass();
		let mut d: i32 = BooleanUtils::to_integer(&parent.equals(c_parent));
		if d == 1 {
			return d;
		}
		d += crate::org::apache::commons::lang3::reflect::inheritance_utils::InheritanceUtils::distance(c_parent, parent);
		return if d > 0 { d + 1 } else { -1 };
	}

	pub fn new() -> crate::org::apache::commons::lang3::reflect::inheritance_utils::InheritanceUtils {
		let mut self_ = InheritanceUtils;
	// empty
		self_
	}
}