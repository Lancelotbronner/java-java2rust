use crate::org::apache::commons::lang3::reflect::*;
use java::lang::reflect::AccessibleObject;

/// Null-safe operations on {@link AccessibleObject}.
struct AccessibleObjects;

impl AccessibleObjects {
	fn is_accessible(accessible_object: &AccessibleObject) -> bool {
		return accessible_object == null || accessible_object.isAccessible();
	}

	fn set_accessible(accessible_object: &AccessibleObject) -> bool {
		if !AccessibleObjects::is_accessible(accessible_object) {
			accessible_object.setAccessible(true);
			return true;
		}
		return false;
	}
}