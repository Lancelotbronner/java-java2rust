/// Wrap an identity key (System.identityHashCode()) so that an object can only be equal() to itself.
/// This is necessary to disambiguate the occasional duplicate identityHashCodes that can occur.
struct IDKey {
	value: java::lang::Object,
	id: i32,
}

impl IDKey {
	fn new(value: &java::lang::Object) -> crate::org::apache::commons::lang3::builder::i_d_key::IDKey {
		let mut self_ = IDKey {
			value: null,
			id: 0,
		};

		// This is the Object hash code
		self_.id = System::identityHashCode(value);
		// There have been some cases (LANG-459) that return the
		// same identity hash code for different objects. So
		// the value is also added to disambiguate these cases.
		self_.value = value;
		self_
	}

	/// Tests if instances are equal.
	/// @param other The other object to compare to
	/// @return if the instances are for the same object
	pub fn equals(&self, other: &java::lang::Object) -> bool {
		if !(java::lang::instance_of::<IDKey>(other)) {
			return false;
		}
		/* final */ let id_key: IDKey = other as IDKey;
		if self.id != id_key.id {
			return false;
		}
		// Note that identity equals is used.
		return self.value == id_key.value;
	}

	/// Gets the hash code, the system identity hash code.
	/// @return the hash code.
	pub fn hash_code(&self) -> i32 {
		return self.id;
	}
}