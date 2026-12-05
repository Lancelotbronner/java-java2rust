use crate::org::apache::commons::lang3::builder::*;
use java::lang::*;
use java::lang::reflect::Field;
use java::util::Objects;

/// Package-private reflection code.
struct Reflection;

impl Reflection {
	/// Delegates to {@link Field#get(Object)} and rethrows {@link IllegalAccessException} as {@link IllegalArgumentException}.
	/// @param field The receiver of the get call.
	/// @param obj   The argument of the get call.
	/// @return The result of the get call.
	/// @throws IllegalArgumentException Thrown after catching {@link IllegalAccessException}.
	fn get_unchecked(field: &Field, obj: &Object) -> Object {
		let r0 = 'try0: {
			return Objects::requireNonNull(field, "field").get(obj);
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<IllegalAccessException>(e) => {
				break 'try0 Err(IllegalArgumentException::new(e));
			},
			Err(_) => (),
			Ok(_) => {
				return Objects::requireNonNull(field, "field").get(obj);
			}
		}
	}
}