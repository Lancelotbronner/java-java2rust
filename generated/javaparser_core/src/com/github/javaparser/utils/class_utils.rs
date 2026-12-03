use java::util::HashMap;
use java::util::Map;

pub struct ClassUtils;

impl ClassUtils {
	// init {  // Rust has no static initializer
	// 	crate::com::github::javaparser::utils::class_utils::primitiveWrapperMap.put(Boolean::TYPE, java::lang::class_of::<Boolean>());
	// 	crate::com::github::javaparser::utils::class_utils::primitiveWrapperMap.put(Byte::TYPE, java::lang::class_of::<Byte>());
	// 	crate::com::github::javaparser::utils::class_utils::primitiveWrapperMap.put(Character::TYPE, java::lang::class_of::<Character>());
	// 	crate::com::github::javaparser::utils::class_utils::primitiveWrapperMap.put(Short::TYPE, java::lang::class_of::<Short>());
	// 	crate::com::github::javaparser::utils::class_utils::primitiveWrapperMap.put(Integer::TYPE, java::lang::class_of::<Integer>());
	// 	crate::com::github::javaparser::utils::class_utils::primitiveWrapperMap.put(Long::TYPE, java::lang::class_of::<Long>());
	// 	crate::com::github::javaparser::utils::class_utils::primitiveWrapperMap.put(Double::TYPE, java::lang::class_of::<Double>());
	// 	crate::com::github::javaparser::utils::class_utils::primitiveWrapperMap.put(Float::TYPE, java::lang::class_of::<Float>());
	// 	crate::com::github::javaparser::utils::class_utils::primitiveWrapperMap.put(Void::TYPE, Void::TYPE);
	// }

	// init {  // Rust has no static initializer
	// 	for /* final */ primitive_class in crate::com::github::javaparser::utils::class_utils::primitiveWrapperMap.keySet() {
	// 		/* final */ let wrapper_class: Class = crate::com::github::javaparser::utils::class_utils::primitiveWrapperMap.get(primitive_class);
	// 		if !primitive_class.equals(wrapper_class) {
	// 			crate::com::github::javaparser::utils::class_utils::wrapperPrimitiveMap.put(wrapper_class, primitive_class);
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
		return crate::com::github::javaparser::utils::class_utils::wrapperPrimitiveMap.containsKey(r#type);
	}
}

static primitiveWrapperMap: java::util::Map = HashMap::new();

static wrapperPrimitiveMap: java::util::Map = HashMap::new();