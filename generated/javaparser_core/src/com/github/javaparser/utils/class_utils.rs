use java::util::HashMap;
use java::util::Map;

pub struct ClassUtils;

impl ClassUtils {
	static primitiveWrapperMap: HashMap</* Java */ java::lang::Class /**/, /* Java */ java::lang::Class /**/> = HashMap::new();

	static wrapperPrimitiveMap: HashMap</* Java */ java::lang::Class /**/, /* Java */ java::lang::Class /**/> = HashMap::new();

	init {
	    primitiveWrapperMap.put(Boolean.TYPE, Boolean.class);
	    primitiveWrapperMap.put(Byte.TYPE, Byte.class);
	    primitiveWrapperMap.put(Character.TYPE, Character.class);
	    primitiveWrapperMap.put(Short.TYPE, Short.class);
	    primitiveWrapperMap.put(Integer.TYPE, Integer.class);
	    primitiveWrapperMap.put(Long.TYPE, Long.class);
	    primitiveWrapperMap.put(Double.TYPE, Double.class);
	    primitiveWrapperMap.put(Float.TYPE, Float.class);
	    primitiveWrapperMap.put(Void.TYPE, Void.TYPE);
	}

	init {
	    for (final Class<?> primitiveClass : primitiveWrapperMap.keySet()) {
	        final Class<?> wrapperClass = primitiveWrapperMap.get(primitiveClass);
	        if (!primitiveClass.equals(wrapperClass)) {
	            wrapperPrimitiveMap.put(wrapperClass, primitiveClass);
	        }
	    }
	}

	/// Returns whether the given {@code type} is a primitive or primitive wrapper ({@link Boolean}, {@link Byte},
	/// {@link Character},
	/// {@link Short}, {@link Integer}, {@link Long}, {@link Double}, {@link Float}).
	/// @param type The class to query or null.
	/// @return true if the given {@code type} is a primitive or primitive wrapper ({@link Boolean}, {@link Byte}, {@link
	/// Character}, {@link Short}, {@link Integer}, {@link Long}, {@link Double}, {@link Float}).
	pub fn is_primitive_or_wrapper(type_: &/* Java */ java::lang::Class /**/) -> bool {
		if type_ == null {
			return false;
		}
		return type_.isPrimitive() || com::github::javaparser::utils::class_utils::ClassUtils::is_primitive_wrapper(type_);
	}

	/// Returns whether the given {@code type} is a primitive wrapper ({@link Boolean}, {@link Byte}, {@link Character},
	/// {@link Short},
	/// {@link Integer}, {@link Long}, {@link Double}, {@link Float}).
	/// @param type The class to query or null.
	/// @return true if the given {@code type} is a primitive wrapper ({@link Boolean}, {@link Byte}, {@link Character},
	/// {@link Short}, {@link Integer}, {@link Long}, {@link Double}, {@link Float}).
	/// @since 3.1
	pub fn is_primitive_wrapper(type_: &/* Java */ java::lang::Class /**/) -> bool {
		return self.wrapper_primitive_map.containsKey(type_);
	}
}