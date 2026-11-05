use java::util::HashMap;
use java::util::Map;

pub struct ClassUtils;

impl ClassUtils {
	// init {  // Rust has no static initializer
	// 	self.primitive_wrapper_map.put(Boolean::TYPE, java::lang::class_of::<Boolean>());
	// 	self.primitive_wrapper_map.put(Byte::TYPE, java::lang::class_of::<Byte>());
	// 	self.primitive_wrapper_map.put(Character::TYPE, java::lang::class_of::<Character>());
	// 	self.primitive_wrapper_map.put(Short::TYPE, java::lang::class_of::<Short>());
	// 	self.primitive_wrapper_map.put(Integer::TYPE, java::lang::class_of::<Integer>());
	// 	self.primitive_wrapper_map.put(Long::TYPE, java::lang::class_of::<Long>());
	// 	self.primitive_wrapper_map.put(Double::TYPE, java::lang::class_of::<Double>());
	// 	self.primitive_wrapper_map.put(Float::TYPE, java::lang::class_of::<Float>());
	// 	self.primitive_wrapper_map.put(Void::TYPE, Void::TYPE);
	// }

	// init {  // Rust has no static initializer
	// 	for /* final */ primitive_class in self.primitive_wrapper_map.keySet() {
	// 		/* final */ let wrapper_class: Class = self.primitive_wrapper_map.get(primitive_class);
	// 		if !primitive_class.equals(wrapper_class) {
	// 			self.wrapper_primitive_map.put(wrapper_class, primitive_class);
	// 		}
	// 	}
	// }

	/// Returns whether the given {@code type} is a primitive or primitive wrapper ({@link Boolean}, {@link Byte},
	/// {@link Character},
	/// {@link Short}, {@link Integer}, {@link Long}, {@link Double}, {@link Float}).
	/// @param type The class to query or null.
	/// @return true if the given {@code type} is a primitive or primitive wrapper ({@link Boolean}, {@link Byte}, {@link
	/// Character}, {@link Short}, {@link Integer}, {@link Long}, {@link Double}, {@link Float}).
	pub fn is_primitive_or_wrapper(r#type: &java::lang::Class) -> bool {
		if r#type == null {
			return false;
		}
		return r#type.isPrimitive() || crate::com::github::javaparser::utils::class_utils::ClassUtils::is_primitive_wrapper(r#type);
	}

	/// Returns whether the given {@code type} is a primitive wrapper ({@link Boolean}, {@link Byte}, {@link Character},
	/// {@link Short},
	/// {@link Integer}, {@link Long}, {@link Double}, {@link Float}).
	/// @param type The class to query or null.
	/// @return true if the given {@code type} is a primitive wrapper ({@link Boolean}, {@link Byte}, {@link Character},
	/// {@link Short}, {@link Integer}, {@link Long}, {@link Double}, {@link Float}).
	/// @since 3.1
	pub fn is_primitive_wrapper(r#type: &java::lang::Class) -> bool {
		return self.wrapper_primitive_map.containsKey(r#type);
	}
}

static primitiveWrapperMap: java::util::Map = HashMap::new();

static wrapperPrimitiveMap: java::util::Map = HashMap::new();