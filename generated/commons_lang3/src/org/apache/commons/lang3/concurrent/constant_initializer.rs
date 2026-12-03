use java::util::Objects;

/// A very simple implementation of the {@link ConcurrentInitializer} interface
/// which always returns the same object.
/// <p>
/// An instance of this class is passed a reference to an object when it is
/// constructed. The {@link #get()} method just returns this object. No
/// synchronization is required.
/// </p>
/// <p>
/// This class is useful for instance for unit testing or in cases where a
/// specific object has to be passed to an object which expects a
/// {@link ConcurrentInitializer}.
/// </p>
/// @param <T> the type of the object managed by this initializer
/// @since 3.0
pub struct ConstantInitializer<T> {
	object: T,
}

impl<T> ConstantInitializer {
	const FMT_TO_STRING: java::lang::String = "ConstantInitializer@%d [ object = %s ]";

	pub fn new(obj: T) -> crate::org::apache::commons::lang3::concurrent::constant_initializer::ConstantInitializer {
		let mut self_ = ConstantInitializer {
			object: null,
		};

		self_.object = obj;
		self_
	}

	/// Compares this object with another one. This implementation returns
	/// <strong>true</strong> if and only if the passed in object is an instance of
	/// {@link ConstantInitializer} which refers to an object equals to the
	/// object managed by this instance.
	/// @param obj the object to compare to
	/// @return a flag whether the objects are equal
	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		if self == obj {
			return true;
		}
		if !(java::lang::instance_of::<ConstantInitializer<?>>(obj)) {
			return false;
		}
		/* final */ let c: ConstantInitializer<?> = obj as ConstantInitializer<?>;
		return Objects::equals(&self.get_object(), &c.get_object());
	}

	/// Gets the object managed by this initializer. This implementation just
	/// returns the object passed to the constructor.
	/// @return the object managed by this initializer
	/// @throws ConcurrentException if an error occurs
	pub fn get(&self) -> T {
		return self.get_object();
	}

	/// Directly returns the object that was passed to the constructor. This is
	/// the same object as returned by {@code get()}. However, this method does
	/// not declare that it throws an exception.
	/// @return the object managed by this initializer
	pub fn get_object(&self) -> T {
		return self.object;
	}

	/// Returns a hash code for this object. This implementation returns the hash
	/// code of the managed object.
	/// @return a hash code for this object
	pub fn hash_code(&self) -> i32 {
		return Objects::hashCode(self.object);
	}

	/// As a {@link ConstantInitializer} is initialized on construction this will
	/// always return true.
	/// @return true.
	/// @since 3.14.0
	pub fn is_initialized(&self) -> bool {
		return true;
	}

	/// Returns a string representation for this object. This string also
	/// contains a string representation of the object managed by this
	/// initializer.
	/// @return a string for this object
	pub fn to_string(&self) -> java::lang::String {
		return String::format(crate::org::apache::commons::lang3::concurrent::constant_initializer::ConstantInitializer::FMT_TO_STRING, &Integer::valueOf(&System::identityHashCode(self)), &self.get_object());
	}
}

impl<T> crate::org::apache::commons::lang3::concurrent::concurrent_initializer::ConcurrentInitializer for ConstantInitializer<T> {}

impl<T> crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier for ConstantInitializer<T> {}