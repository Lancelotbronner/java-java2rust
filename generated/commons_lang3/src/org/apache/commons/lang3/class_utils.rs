use java::lang::reflect::Method;
use java::lang::reflect::Modifier;
use java::util::ArrayList;
use java::util::Collections;
use java::util::Comparator;
use java::util::HashMap;
use java::util::HashSet;
use java::util::Iterator;
use java::util::LinkedHashSet;
use java::util::List;
use java::util::Map;
use java::util::Objects;
use java::util::Set;
use java::util::concurrent::atomic::AtomicReference;
use java::util::stream::Collectors;

/// Operates on classes without using reflection.
/// <p>
/// This class handles invalid {@code null} inputs as best it can. Each method documents its behavior in more detail.
/// </p>
/// <p>
/// The notion of a {@code canonical name} includes the human-readable name for the type, for example {@code int[]}. The
/// non-canonical method variants work with the JVM names, such as {@code [I}.
/// </p>
/// @since 2.0
pub struct ClassUtils;

impl ClassUtils {
	const MAX_DIMENSIONS: i32 = 255;

	pub const PACKAGE_SEPARATOR_CHAR: u16 = '.';

	pub const INNER_CLASS_SEPARATOR_CHAR: u16 = '$';

	// init {  // Rust has no static initializer
	// 	crate::org::apache::commons::lang3::class_utils::NAME_PRIMITIVE_MAP.put(&Boolean::TYPE.getName(), Boolean::TYPE);
	// 	crate::org::apache::commons::lang3::class_utils::NAME_PRIMITIVE_MAP.put(&Byte::TYPE.getName(), Byte::TYPE);
	// 	crate::org::apache::commons::lang3::class_utils::NAME_PRIMITIVE_MAP.put(&Character::TYPE.getName(), Character::TYPE);
	// 	crate::org::apache::commons::lang3::class_utils::NAME_PRIMITIVE_MAP.put(&Double::TYPE.getName(), Double::TYPE);
	// 	crate::org::apache::commons::lang3::class_utils::NAME_PRIMITIVE_MAP.put(&Float::TYPE.getName(), Float::TYPE);
	// 	crate::org::apache::commons::lang3::class_utils::NAME_PRIMITIVE_MAP.put(&Integer::TYPE.getName(), Integer::TYPE);
	// 	crate::org::apache::commons::lang3::class_utils::NAME_PRIMITIVE_MAP.put(&Long::TYPE.getName(), Long::TYPE);
	// 	crate::org::apache::commons::lang3::class_utils::NAME_PRIMITIVE_MAP.put(&Short::TYPE.getName(), Short::TYPE);
	// 	crate::org::apache::commons::lang3::class_utils::NAME_PRIMITIVE_MAP.put(&Void::TYPE.getName(), Void::TYPE);
	// }

	// init {  // Rust has no static initializer
	// 	crate::org::apache::commons::lang3::class_utils::PRIMITIVE_WRAPPER_MAP.put(Boolean::TYPE, java::lang::class_of::<Boolean>());
	// 	crate::org::apache::commons::lang3::class_utils::PRIMITIVE_WRAPPER_MAP.put(Byte::TYPE, java::lang::class_of::<Byte>());
	// 	crate::org::apache::commons::lang3::class_utils::PRIMITIVE_WRAPPER_MAP.put(Character::TYPE, java::lang::class_of::<Character>());
	// 	crate::org::apache::commons::lang3::class_utils::PRIMITIVE_WRAPPER_MAP.put(Short::TYPE, java::lang::class_of::<Short>());
	// 	crate::org::apache::commons::lang3::class_utils::PRIMITIVE_WRAPPER_MAP.put(Integer::TYPE, java::lang::class_of::<Integer>());
	// 	crate::org::apache::commons::lang3::class_utils::PRIMITIVE_WRAPPER_MAP.put(Long::TYPE, java::lang::class_of::<Long>());
	// 	crate::org::apache::commons::lang3::class_utils::PRIMITIVE_WRAPPER_MAP.put(Double::TYPE, java::lang::class_of::<Double>());
	// 	crate::org::apache::commons::lang3::class_utils::PRIMITIVE_WRAPPER_MAP.put(Float::TYPE, java::lang::class_of::<Float>());
	// 	crate::org::apache::commons::lang3::class_utils::PRIMITIVE_WRAPPER_MAP.put(Void::TYPE, Void::TYPE);
	// }

	// init {  // Rust has no static initializer
	// 	crate::org::apache::commons::lang3::class_utils::PRIMITIVE_WRAPPER_MAP.forEach(|primitive_class, wrapper_class| {
	// 		if !primitive_class.equals(wrapper_class) {
	// 			crate::org::apache::commons::lang3::class_utils::WRAPPER_PRIMITIVE_MAP.put(wrapper_class, primitive_class);
	// 		}
	// 	});
	// }

	// init {  // Rust has no static initializer
	// 	/* final */ let map: Map = HashMap::new();
	// 	map.put(&Integer::TYPE.getName(), "I");
	// 	map.put(&Boolean::TYPE.getName(), "Z");
	// 	map.put(&Float::TYPE.getName(), "F");
	// 	map.put(&Long::TYPE.getName(), "J");
	// 	map.put(&Short::TYPE.getName(), "S");
	// 	map.put(&Byte::TYPE.getName(), "B");
	// 	map.put(&Double::TYPE.getName(), "D");
	// 	map.put(&Character::TYPE.getName(), "C");
	// 	crate::org::apache::commons::lang3::class_utils::ABBREVIATION_MAP = Collections::unmodifiableMap(map);
	// 	crate::org::apache::commons::lang3::class_utils::REVERSE_ABBREVIATION_MAP = Collections::unmodifiableMap(&map.entrySet().stream().collect(&Collectors::toMap(Entry::getValue, Entry::getKey)));
	// }

	/// Gets the class comparator, comparing by class name.
	/// @return the class comparator.
	/// @since 3.13.0
	pub fn comparator() -> java::util::Comparator {
		return crate::org::apache::commons::lang3::class_utils::COMPARATOR;
	}

	/// Given a {@link List} of {@link Class} objects, this method converts them into class names.
	/// <p>
	/// A new {@link List} is returned. {@code null} objects will be copied into the returned list as {@code null}.
	/// </p>
	/// @param classes the classes to change
	/// @return a {@link List} of class names corresponding to the Class objects, {@code null} if null input
	/// @throws ClassCastException if {@code classes} contains a non-{@link Class} entry
	pub fn convert_classes_to_class_names(classes: &java::util::List) -> java::util::List {
		return if classes == null { null } else { classes.stream().map(|e| crate::org::apache::commons::lang3::class_utils::ClassUtils::get_name(e, null)).collect(&Collectors::toList()) };
	}

	/// Given a {@link List} of class names, this method converts them into classes.
	/// <p>
	/// A new {@link List} is returned. If the class name cannot be found, {@code null} is stored in the {@link List}. If the
	/// class name in the {@link List} is {@code null}, {@code null} is stored in the output {@link List}.
	/// </p>
	/// @param classNames the classNames to change
	/// @return a {@link List} of Class objects corresponding to the class names, {@code null} if null input
	/// @throws ClassCastException if classNames contains a non String entry
	pub fn convert_class_names_to_classes(class_names: &java::util::List) -> java::util::List {
		if class_names == null {
			unimplemented!();
		}
		/* final */ let classes: List = ArrayList::new(&class_names.size());
		class_names.forEach(|class_name| {
			let r0 = 'try0: {
				classes.add(&Class::forName(class_name));
				break 'try0 Ok(());
			};
			match r0 {
				Err(ex) if java::lang::instance_of::<Exception>(ex) => {
					classes.add(null);
				},
				Err(_) => (),
				Ok(_) => (),
			}
		});
		return classes;
	}

	/// Gets the abbreviated name of a {@link Class}.
	/// @param cls the class to get the abbreviated name for, may be {@code null}
	/// @param lengthHint the desired length of the abbreviated name
	/// @return the abbreviated name or an empty string
	/// @throws IllegalArgumentException if len &lt;= 0
	/// @see #getAbbreviatedName(String, int)
	/// @since 3.4
	pub fn get_abbreviated_name(cls: &java::lang::Class, length_hint: i32) -> java::lang::String {
		if cls == null {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::get_abbreviated_name(&cls.getName(), length_hint)?;
	}

	/// Gets the abbreviated class name from a {@link String}.
	/// <p>
	/// The string passed in is assumed to be a class name - it is not checked.
	/// </p>
	/// <p>
	/// The abbreviation algorithm will shorten the class name, usually without significant loss of meaning.
	/// </p>
	/// <p>
	/// The abbreviated class name will always include the complete package hierarchy. If enough space is available,
	/// rightmost sub-packages will be displayed in full length. The abbreviated package names will be shortened to a single
	/// character.
	/// </p>
	/// <p>
	/// Only package names are shortened, the class simple name remains untouched. (See examples.)
	/// </p>
	/// <p>
	/// The result will be longer than the desired length only if all the package names shortened to a single character plus
	/// the class simple name with the separating dots together are longer than the desired length. In other words, when the
	/// class name cannot be shortened to the desired length.
	/// </p>
	/// <p>
	/// If the class name can be shortened then the final length will be at most {@code lengthHint} characters.
	/// </p>
	/// <p>
	/// If the {@code lengthHint} is zero or negative then the method throws exception. If you want to achieve the shortest
	/// possible version then use {@code 1} as a {@code lengthHint}.
	/// </p>
	/// <table>
	/// <caption>Examples</caption>
	/// <tr>
	/// <td>className</td>
	/// <td>len</td>
	/// <td>return</td>
	/// </tr>
	/// <tr>
	/// <td>null</td>
	/// <td>1</td>
	/// <td>""</td>
	/// </tr>
	/// <tr>
	/// <td>"java.lang.String"</td>
	/// <td>5</td>
	/// <td>"j.l.String"</td>
	/// </tr>
	/// <tr>
	/// <td>"java.lang.String"</td>
	/// <td>15</td>
	/// <td>"j.lang.String"</td>
	/// </tr>
	/// <tr>
	/// <td>"java.lang.String"</td>
	/// <td>30</td>
	/// <td>"java.lang.String"</td>
	/// </tr>
	/// <tr>
	/// <td>"org.apache.commons.lang3.ClassUtils"</td>
	/// <td>18</td>
	/// <td>"o.a.c.l.ClassUtils"</td>
	/// </tr>
	/// </table>
	/// @param className the className to get the abbreviated name for, may be {@code null}
	/// @param lengthHint the desired length of the abbreviated name
	/// @return the abbreviated name or an empty string if the specified class name is {@code null} or empty string. The
	/// abbreviated name may be longer than the desired length if it cannot be abbreviated to the desired length.
	/// @throws IllegalArgumentException if {@code len <= 0}
	/// @since 3.4
	pub fn get_abbreviated_name(class_name: &java::lang::String, length_hint: i32) -> java::lang::String {
		if length_hint <= 0 {
			return Err(IllegalArgumentException::new("len must be > 0"));
		}
		if class_name == null {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		if class_name.length() <= length_hint {
			return class_name;
		}
		/* final */ let abbreviated: [char; _] = class_name.toCharArray();
		let mut target: i32 = 0;
		let mut source: i32 = 0;
		while source < abbreviated.length {
			// copy the next part
			let mut run_ahead_target: i32 = target;
			while source < abbreviated.length && abbreviated[source] != '.' {
				abbreviated[{ let run_ahead_target_ = run_ahead_target; run_ahead_target += 1; run_ahead_target_ }] = abbreviated[{ let source_ = source; source += 1; source_ }];
			}
			target += 1;
			if crate::org::apache::commons::lang3::class_utils::ClassUtils::use_full(run_ahead_target, source, abbreviated.length, length_hint) || target > run_ahead_target {
				target = run_ahead_target;
			}
			// copy the '.' unless it was the last part
			if source < abbreviated.length {
				abbreviated[{ let target_ = target; target += 1; target_ }] = abbreviated[{ let source_ = source; source += 1; source_ }];
			}
		}
		return String::new(abbreviated, 0, target);
	}

	/// Gets a {@link List} of all interfaces implemented by the given class and its superclasses.
	/// <p>
	/// The order is determined by looking through each interface in turn as declared in the source file and following its
	/// hierarchy up. Then each superclass is considered in the same way. Later duplicates are ignored, so the order is
	/// maintained.
	/// </p>
	/// @param cls the class to look up, may be {@code null}
	/// @return the {@link List} of interfaces in order, {@code null} if null input
	pub fn get_all_interfaces(cls: &java::lang::Class) -> java::util::List {
		if cls == null {
			unimplemented!();
		}
		/* final */ let interfaces_found: LinkedHashSet = LinkedHashSet::new();
		crate::org::apache::commons::lang3::class_utils::ClassUtils::get_all_interfaces(cls, interfaces_found);
		return ArrayList::new(interfaces_found);
	}

	/// Gets the interfaces for the specified class.
	/// @param cls the class to look up, may be {@code null}
	/// @param interfacesFound the {@link Set} of interfaces for the class
	fn get_all_interfaces(cls: &mut java::lang::Class, interfaces_found: &java::util::HashSet) {
		while cls != null {
			/* final */ let interfaces: [Class; _] = cls.getInterfaces();
			for /* final */ i in interfaces {
				if interfaces_found.add(i) {
					crate::org::apache::commons::lang3::class_utils::ClassUtils::get_all_interfaces(i, interfaces_found);
				}
			}
			cls = cls.getSuperclass();
		}
	}

	/// Gets a {@link List} of superclasses for the given class.
	/// @param cls the class to look up, may be {@code null}
	/// @return the {@link List} of superclasses in order going up from this one {@code null} if null input
	pub fn get_all_superclasses(cls: &java::lang::Class) -> java::util::List {
		if cls == null {
			unimplemented!();
		}
		/* final */ let classes: List = ArrayList::new();
		let mut superclass: Class = cls.getSuperclass();
		while superclass != null {
			classes.add(superclass);
			superclass = superclass.getSuperclass();
		}
		return classes;
	}

	/// Gets the canonical class name for a {@link Class}.
	/// @param cls the class for which to get the canonical class name; may be null
	/// @return the canonical name of the class, or the empty String
	/// @since 3.7
	/// @see Class#getCanonicalName()
	pub fn get_canonical_name(cls: &java::lang::Class) -> java::lang::String {
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::get_canonical_name(cls, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
	}

	/// Gets the canonical name for a {@link Class}.
	/// @param cls the class for which to get the canonical class name; may be null
	/// @param valueIfNull the return value if null
	/// @return the canonical name of the class, or {@code valueIfNull}
	/// @since 3.7
	/// @see Class#getCanonicalName()
	pub fn get_canonical_name(cls: &java::lang::Class, value_if_null: &java::lang::String) -> java::lang::String {
		if cls == null {
			return value_if_null;
		}
		/* final */ let canonical_name: String = cls.getCanonicalName();
		return if canonical_name == null { value_if_null } else { canonical_name };
	}

	/// Gets the canonical name for an {@link Object}.
	/// @param object the object for which to get the canonical class name; may be null
	/// @return the canonical name of the object, or the empty String
	/// @since 3.7
	/// @see Class#getCanonicalName()
	pub fn get_canonical_name(object: &java::lang::Object) -> java::lang::String {
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::get_canonical_name(object, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
	}

	/// Gets the canonical name for an {@link Object}.
	/// @param object the object for which to get the canonical class name; may be null
	/// @param valueIfNull the return value if null
	/// @return the canonical name of the object or {@code valueIfNull}
	/// @since 3.7
	/// @see Class#getCanonicalName()
	pub fn get_canonical_name(object: &java::lang::Object, value_if_null: &java::lang::String) -> java::lang::String {
		if object == null {
			return value_if_null;
		}
		/* final */ let canonical_name: String = object.getClass().getCanonicalName();
		return if canonical_name == null { value_if_null } else { canonical_name };
	}

	/// Converts a given name of class into canonical format. If name of class is not a name of array class it returns
	/// unchanged name.
	/// <p>
	/// The method does not change the {@code $} separators in case the class is inner class.
	/// </p>
	/// <p>
	/// Example:
	/// <ul>
	/// <li>{@code getCanonicalName("[I") = "int[]"}</li>
	/// <li>{@code getCanonicalName("[Ljava.lang.String;") = "java.lang.String[]"}</li>
	/// <li>{@code getCanonicalName("java.lang.String") = "java.lang.String"}</li>
	/// </ul>
	/// </p>
	/// @param name the name of class.
	/// @return canonical form of class name.
	/// @throws IllegalArgumentException if the class name is invalid
	fn get_canonical_name(name: &java::lang::String) -> java::lang::String {
		let mut class_name: String = StringUtils::delete_whitespace(name);
		if class_name == null {
			unimplemented!();
		}
		let mut dim: i32 = 0;
		/* final */ let len: i32 = class_name.length();
		while dim < len && class_name.charAt(dim) == '[' {
			dim += 1;
			if dim > crate::org::apache::commons::lang3::class_utils::ClassUtils::MAX_DIMENSIONS {
				return Err(IllegalArgumentException::new(&String::format("Maximum array dimension %d exceeded", crate::org::apache::commons::lang3::class_utils::ClassUtils::MAX_DIMENSIONS)));
			}
		}
		if dim >= len {
			return Err(IllegalArgumentException::new(&String::format("Invalid class name %s", name)));
		}
		if dim < 1 {
			return class_name;
		}
		class_name = class_name.substring(dim);
		if class_name.startsWith("L") {
			if !class_name.endsWith(";") || class_name.length() < 3 {
				return Err(IllegalArgumentException::new(&String::format("Invalid class name %s", name)));
			}
			class_name = class_name.substring(1, class_name.length() - 1);
		} else if class_name.length() == 1 {
			/* final */ let primitive: String = crate::org::apache::commons::lang3::class_utils::REVERSE_ABBREVIATION_MAP.get(&class_name.substring(0, 1));
			if primitive == null {
				return Err(IllegalArgumentException::new(&String::format("Invalid class name %s", name)));
			}
			class_name = primitive;
		} else {
			return Err(IllegalArgumentException::new(&String::format("Invalid class name %s", name)));
		}
		/* final */ let canonical_class_name_buffer: StringBuilder = StringBuilder::new(class_name.length() + dim * 2);
		canonical_class_name_buffer.append(class_name);
		for i in 0..dim {
			canonical_class_name_buffer.append("[]");
		}
		return canonical_class_name_buffer.toString();
	}

	/// Gets the (initialized) class represented by {@code className} using the {@code classLoader}. This implementation
	/// supports the syntaxes "{@code java.util.Map.Entry[]}", "{@code java.util.Map$Entry[]}",
	/// "{@code [Ljava.util.Map.Entry;}", and "{@code [Ljava.util.Map$Entry;}".
	/// @param classLoader the class loader to use to load the class
	/// @param className the class name
	/// @return the class represented by {@code className} using the {@code classLoader}
	/// @throws NullPointerException if the className is null
	/// @throws ClassNotFoundException if the class is not found
	pub fn get_class(class_loader: &java::lang::ClassLoader, class_name: &java::lang::String) -> java::lang::Class {
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::get_class(class_loader, class_name, true)?;
	}

	/// Gets the class represented by {@code className} using the {@code classLoader}. This implementation supports the
	/// syntaxes "{@code java.util.Map.Entry[]}", "{@code java.util.Map$Entry[]}", "{@code [Ljava.util.Map.Entry;}", and
	/// "{@code [Ljava.util.Map$Entry;}".
	/// @param classLoader the class loader to use to load the class
	/// @param className the class name
	/// @param initialize whether the class must be initialized
	/// @return the class represented by {@code className} using the {@code classLoader}
	/// @throws NullPointerException if the className is null
	/// @throws ClassNotFoundException if the class is not found
	pub fn get_class(class_loader: &java::lang::ClassLoader, class_name: &java::lang::String, initialize: bool) -> java::lang::Class {
		// This method was re-written to avoid recursion and stack overflows found by fuzz testing.
		let mut next: String = class_name;
		let mut last_dot_index: i32 = -1;
		loop {
			let r0 = 'try0: {
				/* final */ let clazz: Class = crate::org::apache::commons::lang3::class_utils::ClassUtils::get_primitive_class(next);
				return if clazz != null { clazz } else { Class::forName(&crate::org::apache::commons::lang3::class_utils::ClassUtils::to_canonical_name(next), initialize, class_loader) };
				break 'try0 Ok(());
			};
			match r0 {
				Err(ex) if java::lang::instance_of::<ClassNotFoundException>(ex) => {
					last_dot_index = next.lastIndexOf(crate::org::apache::commons::lang3::class_utils::ClassUtils::PACKAGE_SEPARATOR_CHAR);
					if last_dot_index != -1 {
						next = next.substring(0, last_dot_index) + crate::org::apache::commons::lang3::class_utils::ClassUtils::INNER_CLASS_SEPARATOR_CHAR + next.substring(last_dot_index + 1);
					}
				},
				Err(_) => (),
				Ok(_) => {
					return if clazz != null { clazz } else { Class::forName(&crate::org::apache::commons::lang3::class_utils::ClassUtils::to_canonical_name(next), initialize, class_loader) };
				}
			}
			if !(last_dot_index != -1) {
				break;
			}
		}
		break 'try0 Err(ClassNotFoundException::new(next));
	}

	/// Gets the (initialized) class represented by {@code className} using the current thread's context class loader.
	/// This implementation supports the syntaxes "{@code java.util.Map.Entry[]}", "{@code java.util.Map$Entry[]}",
	/// "{@code [Ljava.util.Map.Entry;}", and "{@code [Ljava.util.Map$Entry;}".
	/// @param className the class name
	/// @return the class represented by {@code className} using the current thread's context class loader
	/// @throws NullPointerException if the className is null
	/// @throws ClassNotFoundException if the class is not found
	pub fn get_class(class_name: &java::lang::String) -> java::lang::Class {
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::get_class(class_name, true);
	}

	/// Gets the class represented by {@code className} using the current thread's context class loader. This
	/// implementation supports the syntaxes "{@code java.util.Map.Entry[]}", "{@code java.util.Map$Entry[]}",
	/// "{@code [Ljava.util.Map.Entry;}", and "{@code [Ljava.util.Map$Entry;}".
	/// @param className the class name
	/// @param initialize whether the class must be initialized
	/// @return the class represented by {@code className} using the current thread's context class loader
	/// @throws NullPointerException if the className is null
	/// @throws ClassNotFoundException if the class is not found
	pub fn get_class(class_name: &java::lang::String, initialize: bool) -> java::lang::Class {
		/* final */ let context_c_l: ClassLoader = Thread::currentThread().getContextClassLoader();
		/* final */ let loader: ClassLoader = if context_c_l == null { java::lang::class_of::<ClassUtils>().getClassLoader() } else { context_c_l };
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::get_class(loader, class_name, initialize)?;
	}

	/// Delegates to {@link Class#getComponentType()} using generics.
	/// @param <T> The array class type.
	/// @param cls A class or null.
	/// @return The array component type or null.
	/// @see Class#getComponentType()
	/// @since 3.13.0
	pub fn get_component_type<T>(cls: &java::lang::Class) -> java::lang::Class {
		return if cls == null { null } else { cls.getComponentType() as Class };
	}

	/// Null-safe version of {@code cls.getName()}
	/// @param cls the class for which to get the class name; may be null
	/// @return the class name or the empty string in case the argument is {@code null}
	/// @since 3.7
	/// @see Class#getSimpleName()
	pub fn get_name(cls: &java::lang::Class) -> java::lang::String {
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::get_name(cls, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
	}

	/// Null-safe version of {@code cls.getName()}
	/// @param cls the class for which to get the class name; may be null
	/// @param valueIfNull the return value if the argument {@code cls} is {@code null}
	/// @return the class name or {@code valueIfNull}
	/// @since 3.7
	/// @see Class#getName()
	pub fn get_name(cls: &java::lang::Class, value_if_null: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::get_name(cls, value_if_null, false);
	}

	fn get_name(cls: &java::lang::Class, value_if_null: &java::lang::String, simple: bool) -> java::lang::String {
		return if cls == null { value_if_null } else { if simple { cls.getSimpleName() } else { cls.getName() } };
	}

	/// Null-safe version of {@code object.getClass().getName()}
	/// @param object the object for which to get the class name; may be null
	/// @return the class name or the empty String
	/// @since 3.7
	/// @see Class#getSimpleName()
	pub fn get_name(object: &java::lang::Object) -> java::lang::String {
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::get_name(object, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
	}

	/// Null-safe version of {@code object.getClass().getSimpleName()}
	/// @param object the object for which to get the class name; may be null
	/// @param valueIfNull the value to return if {@code object} is {@code null}
	/// @return the class name or {@code valueIfNull}
	/// @since 3.0
	/// @see Class#getName()
	pub fn get_name(object: &java::lang::Object, value_if_null: &java::lang::String) -> java::lang::String {
		return if object == null { value_if_null } else { object.getClass().getName() };
	}

	/// Gets the package name from the canonical name of a {@link Class}.
	/// @param cls the class to get the package name for, may be {@code null}.
	/// @return the package name or an empty string
	/// @since 2.4
	pub fn get_package_canonical_name(cls: &java::lang::Class) -> java::lang::String {
		if cls == null {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::get_package_canonical_name(&cls.getName());
	}

	/// Gets the package name from the class name of an {@link Object}.
	/// @param object the class to get the package name for, may be null
	/// @param valueIfNull the value to return if null
	/// @return the package name of the object, or the null value
	/// @since 2.4
	pub fn get_package_canonical_name(object: &java::lang::Object, value_if_null: &java::lang::String) -> java::lang::String {
		if object == null {
			return value_if_null;
		}
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::get_package_canonical_name(&object.getClass().getName());
	}

	/// Gets the package name from the class name.
	/// <p>
	/// The string passed in is assumed to be a class name - it is not checked.
	/// </p>
	/// <p>
	/// If the class is in the default package, return an empty string.
	/// </p>
	/// @param name the name to get the package name for, may be {@code null}
	/// @return the package name or an empty string
	/// @since 2.4
	pub fn get_package_canonical_name(name: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::get_package_name(&crate::org::apache::commons::lang3::class_utils::ClassUtils::get_canonical_name(name));
	}

	/// Gets the package name of a {@link Class}.
	/// @param cls the class to get the package name for, may be {@code null}.
	/// @return the package name or an empty string
	pub fn get_package_name(cls: &java::lang::Class) -> java::lang::String {
		if cls == null {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::get_package_name(&cls.getName());
	}

	/// Gets the package name of an {@link Object}.
	/// @param object the class to get the package name for, may be null
	/// @param valueIfNull the value to return if null
	/// @return the package name of the object, or the null value
	pub fn get_package_name(object: &java::lang::Object, value_if_null: &java::lang::String) -> java::lang::String {
		if object == null {
			return value_if_null;
		}
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::get_package_name(&object.getClass());
	}

	/// Gets the package name from a {@link String}.
	/// <p>
	/// The string passed in is assumed to be a class name.
	/// </p>
	/// <p>
	/// If the class is unpackaged, return an empty string.
	/// </p>
	/// @param className the className to get the package name for, may be {@code null}.
	/// @return the package name or an empty string.
	pub fn get_package_name(class_name: &mut java::lang::String) -> java::lang::String {
		if StringUtils::is_empty(class_name) {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		let mut i: i32 = 0;
		// Strip array encoding
		while class_name.charAt(i) == '[' {
			i += 1;
		}
		class_name = class_name.substring(i);
		// Strip Object type encoding
		if class_name.charAt(0) == 'L' && class_name.charAt(class_name.length() - 1) == ';' {
			class_name = class_name.substring(1);
		}
		i = class_name.lastIndexOf(crate::org::apache::commons::lang3::class_utils::ClassUtils::PACKAGE_SEPARATOR_CHAR);
		if i == -1 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		return class_name.substring(0, i);
	}

	/// Gets the primitive class for the given class name, for example "byte".
	/// @param className the primitive class for the given class name.
	/// @return the primitive class.
	fn get_primitive_class(class_name: &java::lang::String) -> java::lang::Class {
		return crate::org::apache::commons::lang3::class_utils::NAME_PRIMITIVE_MAP.get(class_name);
	}

	/// Gets the desired Method much like {@code Class.getMethod}, however it ensures that the returned Method is from a
	/// public class or interface and not from an anonymous inner class. This means that the Method is invokable and doesn't
	/// fall foul of Java bug (<a href="https://bugs.java.com/bugdatabase/view_bug.do?bug_id=4071957">4071957</a>).
	/// <pre>
	/// {@code Set set = Collections.unmodifiableSet(...);
	/// Method method = ClassUtils.getPublicMethod(set.getClass(), "isEmpty",  new Class[0]);
	/// Object result = method.invoke(set, new Object[]);}
	/// </pre>
	/// @param cls the class to check, not null
	/// @param methodName the name of the method
	/// @param parameterTypes the list of parameters
	/// @return the method
	/// @throws NullPointerException if the class is null
	/// @throws SecurityException if a security violation occurred
	/// @throws NoSuchMethodException if the method is not found in the given class or if the method doesn't conform with the
	/// requirements
	pub fn get_public_method(cls: &java::lang::Class, method_name: &java::lang::String, parameter_types: &[java::lang::Class]) -> java::lang::reflect::Method {
		/* final */ let declared_method: Method = cls.getMethod(method_name, parameter_types);
		if crate::org::apache::commons::lang3::class_utils::ClassUtils::is_public(&declared_method.getDeclaringClass()) {
			return declared_method;
		}
		/* final */ let candidate_classes: List = ArrayList::new(&crate::org::apache::commons::lang3::class_utils::ClassUtils::get_all_interfaces(cls));
		candidate_classes.addAll(&crate::org::apache::commons::lang3::class_utils::ClassUtils::get_all_superclasses(cls));
		for /* final */ candidate_class in candidate_classes {
			if !crate::org::apache::commons::lang3::class_utils::ClassUtils::is_public(candidate_class) {
				continue;
			}
			/* final */ let mut candidate_method: Method;
			let r0 = 'try0: {
				candidate_method = candidate_class.getMethod(method_name, parameter_types);
				break 'try0 Ok(());
			};
			match r0 {
				Err(ex) if java::lang::instance_of::<NoSuchMethodException>(ex) => {
					continue;
				},
				Err(_) => (),
				Ok(_) => (),
			}
			if Modifier::isPublic(&candidate_method.getDeclaringClass().getModifiers()) {
				return candidate_method;
			}
		}
		break 'try0 Err(NoSuchMethodException::new("Can't find a public method for " + method_name + " " + ArrayUtils::to_string(parameter_types)));
	}

	/// Gets the canonical name minus the package name from a {@link Class}.
	/// @param cls the class for which to get the short canonical class name; may be null
	/// @return the canonical name without the package name or an empty string
	/// @since 2.4
	/// @see Class#getCanonicalName()
	pub fn get_short_canonical_name(cls: &java::lang::Class) -> java::lang::String {
		return if cls == null { crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY } else { crate::org::apache::commons::lang3::class_utils::ClassUtils::get_short_canonical_name(&cls.getCanonicalName()) };
	}

	/// Gets the canonical name minus the package name for an {@link Object}.
	/// @param object the class to get the short name for, may be null
	/// @param valueIfNull the value to return if null
	/// @return the canonical name of the object without the package name, or the null value
	/// @since 2.4
	/// @see Class#getCanonicalName()
	pub fn get_short_canonical_name(object: &java::lang::Object, value_if_null: &java::lang::String) -> java::lang::String {
		return if object == null { value_if_null } else { crate::org::apache::commons::lang3::class_utils::ClassUtils::get_short_canonical_name(&object.getClass()) };
	}

	/// Gets the canonical name minus the package name from a String.
	/// <p>
	/// The string passed in is assumed to be a class name - it is not checked.
	/// </p>
	/// <p>
	/// Note that this method is mainly designed to handle the arrays and primitives properly. If the class is an inner class
	/// then the result value will not contain the outer classes. This way the behavior of this method is different from
	/// {@link #getShortClassName(String)}. The argument in that case is class name and not canonical name and the return
	/// value retains the outer classes.
	/// </p>
	/// <p>
	/// Note that there is no way to reliably identify the part of the string representing the package hierarchy and the part
	/// that is the outer class or classes in case of an inner class. Trying to find the class would require reflective call
	/// and the class itself may not even be on the class path. Relying on the fact that class names start with capital
	/// letter and packages with lower case is heuristic.
	/// </p>
	/// <p>
	/// It is recommended to use {@link #getShortClassName(String)} for cases when the class is an inner class and use this
	/// method for cases it is designed for.
	/// </p>
	/// <table>
	/// <caption>Examples</caption>
	/// <tr>
	/// <td>return value</td>
	/// <td>input</td>
	/// </tr>
	/// <tr>
	/// <td>{@code ""}</td>
	/// <td>{@code (String) null}</td>
	/// </tr>
	/// <tr>
	/// <td>{@code "Map.Entry"}</td>
	/// <td>{@code java.util.Map.Entry.class.getName()}</td>
	/// </tr>
	/// <tr>
	/// <td>{@code "Entry"}</td>
	/// <td>{@code java.util.Map.Entry.class.getCanonicalName()}</td>
	/// </tr>
	/// <tr>
	/// <td>{@code "ClassUtils"}</td>
	/// <td>{@code "org.apache.commons.lang3.ClassUtils"}</td>
	/// </tr>
	/// <tr>
	/// <td>{@code "ClassUtils[]"}</td>
	/// <td>{@code "[Lorg.apache.commons.lang3.ClassUtils;"}</td>
	/// </tr>
	/// <tr>
	/// <td>{@code "ClassUtils[][]"}</td>
	/// <td>{@code "[[Lorg.apache.commons.lang3.ClassUtils;"}</td>
	/// </tr>
	/// <tr>
	/// <td>{@code "ClassUtils[]"}</td>
	/// <td>{@code "org.apache.commons.lang3.ClassUtils[]"}</td>
	/// </tr>
	/// <tr>
	/// <td>{@code "ClassUtils[][]"}</td>
	/// <td>{@code "org.apache.commons.lang3.ClassUtils[][]"}</td>
	/// </tr>
	/// <tr>
	/// <td>{@code "int[]"}</td>
	/// <td>{@code "[I"}</td>
	/// </tr>
	/// <tr>
	/// <td>{@code "int[]"}</td>
	/// <td>{@code int[].class.getCanonicalName()}</td>
	/// </tr>
	/// <tr>
	/// <td>{@code "int[]"}</td>
	/// <td>{@code int[].class.getName()}</td>
	/// </tr>
	/// <tr>
	/// <td>{@code "int[][]"}</td>
	/// <td>{@code "[[I"}</td>
	/// </tr>
	/// <tr>
	/// <td>{@code "int[]"}</td>
	/// <td>{@code "int[]"}</td>
	/// </tr>
	/// <tr>
	/// <td>{@code "int[][]"}</td>
	/// <td>{@code "int[][]"}</td>
	/// </tr>
	/// </table>
	/// @param canonicalName the class name to get the short name for
	/// @return the canonical name of the class without the package name or an empty string
	/// @since 2.4
	pub fn get_short_canonical_name(canonical_name: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::get_short_class_name(&crate::org::apache::commons::lang3::class_utils::ClassUtils::get_canonical_name(canonical_name));
	}

	/// Gets the class name minus the package name from a {@link Class}.
	/// <p>
	/// This method simply gets the name using {@code Class.getName()} and then calls {@link #getShortClassName(String)}. See
	/// relevant notes there.
	/// </p>
	/// @param cls the class to get the short name for.
	/// @return the class name without the package name or an empty string. If the class is an inner class then the returned
	/// value will contain the outer class or classes separated with {@code .} (dot) character.
	pub fn get_short_class_name(cls: &java::lang::Class) -> java::lang::String {
		if cls == null {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::get_short_class_name(&cls.getName());
	}

	/// Gets the class name of the {@code object} without the package name or names.
	/// <p>
	/// The method looks up the class of the object and then converts the name of the class invoking
	/// {@link #getShortClassName(Class)} (see relevant notes there).
	/// </p>
	/// @param object the class to get the short name for, may be {@code null}
	/// @param valueIfNull the value to return if the object is {@code null}
	/// @return the class name of the object without the package name, or {@code valueIfNull} if the argument {@code object}
	/// is {@code null}
	pub fn get_short_class_name(object: &java::lang::Object, value_if_null: &java::lang::String) -> java::lang::String {
		if object == null {
			return value_if_null;
		}
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::get_short_class_name(&object.getClass());
	}

	/// Gets the class name minus the package name from a String.
	/// <p>
	/// The string passed in is assumed to be a class name - it is not checked. The string has to be formatted the way as the
	/// JDK method {@code Class.getName()} returns it, and not the usual way as we write it, for example in import
	/// statements, or as it is formatted by {@code Class.getCanonicalName()}.
	/// </p>
	/// <p>
	/// The difference is significant only in case of classes that are inner classes of some other classes. In this case
	/// the separator between the outer and inner class (possibly on multiple hierarchy level) has to be {@code $} (dollar
	/// sign) and not {@code .} (dot), as it is returned by {@code Class.getName()}
	/// </p>
	/// <p>
	/// Note that this method is called from the {@link #getShortClassName(Class)} method using the string returned by
	/// {@code Class.getName()}.
	/// </p>
	/// <p>
	/// Note that this method differs from {@link #getSimpleName(Class)} in that this will return, for example
	/// {@code "Map.Entry"} whilst the {@link Class} variant will simply return {@code "Entry"}. In this example
	/// the argument {@code className} is the string {@code java.util.Map$Entry} (note the {@code $} sign).
	/// </p>
	/// @param className the className to get the short name for. It has to be formatted as returned by
	/// {@code Class.getName()} and not {@code Class.getCanonicalName()}
	/// @return the class name of the class without the package name or an empty string. If the class is an inner class then
	/// value contains the outer class or classes and the separator is replaced to be {@code .} (dot) character.
	pub fn get_short_class_name(class_name: &mut java::lang::String) -> java::lang::String {
		if StringUtils::is_empty(class_name) {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		/* final */ let array_prefix: StringBuilder = StringBuilder::new();
		// Handle array encoding
		if class_name.startsWith("[") {
			while class_name.charAt(0) == '[' {
				class_name = class_name.substring(1);
				array_prefix.append("[]");
			}
			// Strip Object type encoding
			if class_name.charAt(0) == 'L' && class_name.charAt(class_name.length() - 1) == ';' {
				class_name = class_name.substring(1, class_name.length() - 1);
			}
			if crate::org::apache::commons::lang3::class_utils::REVERSE_ABBREVIATION_MAP.containsKey(class_name) {
				class_name = crate::org::apache::commons::lang3::class_utils::REVERSE_ABBREVIATION_MAP.get(class_name);
			}
		}
		/* final */ let last_dot_idx: i32 = class_name.lastIndexOf(crate::org::apache::commons::lang3::class_utils::ClassUtils::PACKAGE_SEPARATOR_CHAR);
		/* final */ let inner_idx: i32 = class_name.indexOf(crate::org::apache::commons::lang3::class_utils::ClassUtils::INNER_CLASS_SEPARATOR_CHAR, if last_dot_idx == -1 { 0 } else { last_dot_idx + 1 });
		let mut out: String = class_name.substring(last_dot_idx + 1);
		if inner_idx != -1 {
			out = out.replace(crate::org::apache::commons::lang3::class_utils::ClassUtils::INNER_CLASS_SEPARATOR_CHAR, crate::org::apache::commons::lang3::class_utils::ClassUtils::PACKAGE_SEPARATOR_CHAR);
		}
		return out + array_prefix;
	}

	/// Null-safe version of {@code cls.getSimpleName()}
	/// @param cls the class for which to get the simple name; may be null
	/// @return the simple class name or the empty string in case the argument is {@code null}
	/// @since 3.0
	/// @see Class#getSimpleName()
	pub fn get_simple_name(cls: &java::lang::Class) -> java::lang::String {
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::get_simple_name(cls, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
	}

	/// Null-safe version of {@code cls.getSimpleName()}
	/// @param cls the class for which to get the simple name; may be null
	/// @param valueIfNull the value to return if null
	/// @return the simple class name or {@code valueIfNull} if the argument {@code cls} is {@code null}
	/// @since 3.0
	/// @see Class#getSimpleName()
	pub fn get_simple_name(cls: &java::lang::Class, value_if_null: &java::lang::String) -> java::lang::String {
		return if cls == null { value_if_null } else { cls.getSimpleName() };
	}

	/// Null-safe version of {@code object.getClass().getSimpleName()}
	/// <p>
	/// It is to note that this method is overloaded and in case the argument {@code object} is a {@link Class} object then
	/// the {@link #getSimpleName(Class)} will be invoked. If this is a significant possibility then the caller should check
	/// this case and call {@code
	/// getSimpleName(Class.class)} or just simply use the string literal {@code "Class"}, which is the result of the method
	/// in that case.
	/// </p>
	/// @param object the object for which to get the simple class name; may be null
	/// @return the simple class name or the empty string in case the argument is {@code null}
	/// @since 3.7
	/// @see Class#getSimpleName()
	pub fn get_simple_name(object: &java::lang::Object) -> java::lang::String {
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::get_simple_name(object, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
	}

	/// Null-safe version of {@code object.getClass().getSimpleName()}
	/// @param object the object for which to get the simple class name; may be null
	/// @param valueIfNull the value to return if {@code object} is {@code null}
	/// @return the simple class name or {@code valueIfNull} if the argument {@code object} is {@code null}
	/// @since 3.0
	/// @see Class#getSimpleName()
	pub fn get_simple_name(object: &java::lang::Object, value_if_null: &java::lang::String) -> java::lang::String {
		return if object == null { value_if_null } else { object.getClass().getSimpleName() };
	}

	/// Gets an {@link Iterable} that can iterate over a class hierarchy in ascending (subclass to superclass) order,
	/// excluding interfaces.
	/// @param type the type to get the class hierarchy from
	/// @return Iterable an Iterable over the class hierarchy of the given class
	/// @since 3.2
	pub fn hierarchy(r#type: &java::lang::Class) -> java::lang::Iterable {
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::hierarchy(r#type, crate::org::apache::commons::lang3::class_utils::Interfaces::Exclude);
	}

	/// Gets an {@link Iterable} that can iterate over a class hierarchy in ascending (subclass to superclass) order.
	/// @param type the type to get the class hierarchy from
	/// @param interfacesBehavior switch indicating whether to include or exclude interfaces
	/// @return Iterable an Iterable over the class hierarchy of the given class
	/// @since 3.2
	pub fn hierarchy(r#type: &java::lang::Class, interfaces_behavior: &crate::org::apache::commons::lang3::class_utils::Interfaces) -> java::lang::Iterable {
		/* final */ let classes: Iterable = || {
			/* final */ let next: AtomicReference = AtomicReference::new(r#type);
			return Anon::new();
		};
		if interfaces_behavior != crate::org::apache::commons::lang3::class_utils::Interfaces::Include {
			return classes;
		}
		return || {
			/* final */ let seen_interfaces: Set = HashSet::new();
			/* final */ let wrapped: Iterator = classes.iterator();
			return Anon_2::new();
		};
	}

	/// Tests whether one {@link Class} can be assigned to a variable of another {@link Class}.
	/// <p>
	/// Unlike the {@link Class#isAssignableFrom(java.lang.Class)} method, this method takes into account widenings of
	/// primitive classes and {@code null}s.
	/// </p>
	/// <p>
	/// Primitive widenings allow an int to be assigned to a long, float or double. This method returns the correct result
	/// for these cases.
	/// </p>
	/// <p>
	/// {@code null} may be assigned to any reference type. This method will return {@code true} if {@code null} is passed in
	/// and the toClass is non-primitive.
	/// </p>
	/// <p>
	/// Specifically, this method tests whether the type represented by the specified {@link Class} parameter can be
	/// converted to the type represented by this {@link Class} object via an identity conversion widening primitive or
	/// widening reference conversion. See <em><a href="https://docs.oracle.com/javase/specs/">The Java Language
	/// Specification</a></em>, sections 5.1.1, 5.1.2 and 5.1.4 for details.
	/// </p>
	/// <p>
	/// <strong>Since Lang 3.0,</strong> this method will default behavior for calculating assignability between primitive
	/// and wrapper types <em>corresponding to the running Java version</em>; i.e. autoboxing will be the default behavior in
	/// VMs running Java versions &gt; 1.5.
	/// </p>
	/// @param cls the Class to check, may be null
	/// @param toClass the Class to try to assign into, returns false if null
	/// @return {@code true} if assignment possible
	pub fn is_assignable(cls: &java::lang::Class, to_class: &java::lang::Class) -> bool {
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::is_assignable(cls, to_class, true);
	}

	/// Tests whether one {@link Class} can be assigned to a variable of another {@link Class}.
	/// <p>
	/// Unlike the {@link Class#isAssignableFrom(java.lang.Class)} method, this method takes into account widenings of
	/// primitive classes and {@code null}s.
	/// </p>
	/// <p>
	/// Primitive widenings allow an int to be assigned to a long, float or double. This method returns the correct result
	/// for these cases.
	/// </p>
	/// <p>
	/// {@code null} may be assigned to any reference type. This method will return {@code true} if {@code null} is passed in
	/// and the toClass is non-primitive.
	/// </p>
	/// <p>
	/// Specifically, this method tests whether the type represented by the specified {@link Class} parameter can be
	/// converted to the type represented by this {@link Class} object via an identity conversion widening primitive or
	/// widening reference conversion. See <em><a href="https://docs.oracle.com/javase/specs/">The Java Language
	/// Specification</a></em>, sections 5.1.1, 5.1.2 and 5.1.4 for details.
	/// </p>
	/// @param cls the Class to check, may be null
	/// @param toClass the Class to try to assign into, returns false if null
	/// @param autoboxing whether to use implicit autoboxing/unboxing between primitives and wrappers
	/// @return {@code true} if assignment possible
	pub fn is_assignable(cls: &mut java::lang::Class, to_class: &java::lang::Class, autoboxing: bool) -> bool {
		if to_class == null {
			return false;
		}
		// have to check for null, as isAssignableFrom doesn't
		if cls == null {
			return !to_class.isPrimitive();
		}
		// autoboxing:
		if autoboxing {
			if cls.isPrimitive() && !to_class.isPrimitive() {
				cls = crate::org::apache::commons::lang3::class_utils::ClassUtils::primitive_to_wrapper(cls);
				if cls == null {
					return false;
				}
			}
			if to_class.isPrimitive() && !cls.isPrimitive() {
				cls = crate::org::apache::commons::lang3::class_utils::ClassUtils::wrapper_to_primitive(cls);
				if cls == null {
					return false;
				}
			}
		}
		if cls.equals(to_class) {
			return true;
		}
		if cls.isPrimitive() {
			if !to_class.isPrimitive() {
				return false;
			}
			if Integer::TYPE.equals(cls) {
				return Long::TYPE.equals(to_class) || Float::TYPE.equals(to_class) || Double::TYPE.equals(to_class);
			}
			if Long::TYPE.equals(cls) {
				return Float::TYPE.equals(to_class) || Double::TYPE.equals(to_class);
			}
			if Boolean::TYPE.equals(cls) {
				return false;
			}
			if Double::TYPE.equals(cls) {
				return false;
			}
			if Float::TYPE.equals(cls) {
				return Double::TYPE.equals(to_class);
			}
			if Character::TYPE.equals(cls) || Short::TYPE.equals(cls) {
				return Integer::TYPE.equals(to_class) || Long::TYPE.equals(to_class) || Float::TYPE.equals(to_class) || Double::TYPE.equals(to_class);
			}
			if Byte::TYPE.equals(cls) {
				return Short::TYPE.equals(to_class) || Integer::TYPE.equals(to_class) || Long::TYPE.equals(to_class) || Float::TYPE.equals(to_class) || Double::TYPE.equals(to_class);
			}
			// should never get here
			return false;
		}
		return to_class.isAssignableFrom(cls);
	}

	/// Tests whether an array of Classes can be assigned to another array of Classes.
	/// <p>
	/// This method calls {@link #isAssignable(Class, Class) isAssignable} for each Class pair in the input arrays. It can be
	/// used to check if a set of arguments (the first parameter) are suitably compatible with a set of method parameter
	/// types (the second parameter).
	/// </p>
	/// <p>
	/// Unlike the {@link Class#isAssignableFrom(java.lang.Class)} method, this method takes into account widenings of
	/// primitive classes and {@code null}s.
	/// </p>
	/// <p>
	/// Primitive widenings allow an int to be assigned to a {@code long}, {@code float} or {@code double}. This method
	/// returns the correct result for these cases.
	/// </p>
	/// <p>
	/// {@code null} may be assigned to any reference type. This method will return {@code true} if {@code null} is passed in
	/// and the toClass is non-primitive.
	/// </p>
	/// <p>
	/// Specifically, this method tests whether the type represented by the specified {@link Class} parameter can be
	/// converted to the type represented by this {@link Class} object via an identity conversion widening primitive or
	/// widening reference conversion. See <em><a href="https://docs.oracle.com/javase/specs/">The Java Language
	/// Specification</a></em>, sections 5.1.1, 5.1.2 and 5.1.4 for details.
	/// </p>
	/// <p>
	/// <strong>Since Lang 3.0,</strong> this method will default behavior for calculating assignability between primitive
	/// and wrapper types <em>corresponding to the running Java version</em>; i.e. autoboxing will be the default behavior in
	/// VMs running Java versions &gt; 1.5.
	/// </p>
	/// @param classArray the array of Classes to check, may be {@code null}
	/// @param toClassArray the array of Classes to try to assign into, may be {@code null}
	/// @return {@code true} if assignment possible
	pub fn is_assignable(class_array: &[java::lang::Class], to_class_array: &[java::lang::Class]) -> bool {
		return crate::org::apache::commons::lang3::class_utils::ClassUtils::is_assignable(class_array, to_class_array, true);
	}

	/// Tests whether an array of Classes can be assigned to another array of Classes.
	/// <p>
	/// This method calls {@link #isAssignable(Class, Class) isAssignable} for each Class pair in the input arrays. It can be
	/// used to check if a set of arguments (the first parameter) are suitably compatible with a set of method parameter
	/// types (the second parameter).
	/// </p>
	/// <p>
	/// Unlike the {@link Class#isAssignableFrom(java.lang.Class)} method, this method takes into account widenings of
	/// primitive classes and {@code null}s.
	/// </p>
	/// <p>
	/// Primitive widenings allow an int to be assigned to a {@code long}, {@code float} or {@code double}. This method
	/// returns the correct result for these cases.
	/// </p>
	/// <p>
	/// {@code null} may be assigned to any reference type. This method will return {@code true} if {@code null} is passed in
	/// and the toClass is non-primitive.
	/// </p>
	/// <p>
	/// Specifically, this method tests whether the type represented by the specified {@link Class} parameter can be
	/// converted to the type represented by this {@link Class} object via an identity conversion widening primitive or
	/// widening reference conversion. See <em><a href="https://docs.oracle.com/javase/specs/">The Java Language
	/// Specification</a></em>, sections 5.1.1, 5.1.2 and 5.1.4 for details.
	/// </p>
	/// @param classArray the array of Classes to check, may be {@code null}
	/// @param toClassArray the array of Classes to try to assign into, may be {@code null}
	/// @param autoboxing whether to use implicit autoboxing/unboxing between primitives and wrappers
	/// @return {@code true} if assignment possible
	pub fn is_assignable(class_array: &mut [java::lang::Class], to_class_array: &mut [java::lang::Class], autoboxing: bool) -> bool {
		if !ArrayUtils::is_same_length(class_array, to_class_array) {
			return false;
		}
		class_array = ArrayUtils::null_to_empty(class_array);
		to_class_array = ArrayUtils::null_to_empty(to_class_array);
		for i in 0..class_array.length {
			if !crate::org::apache::commons::lang3::class_utils::ClassUtils::is_assignable(class_array[i], to_class_array[i], autoboxing) {
				return false;
			}
		}
		return true;
	}

	/// Tests whether the specified class an inner class or static nested class.
	/// @param cls the class to check, may be null
	/// @return {@code true} if the class is an inner or static nested class, false if not or {@code null}
	pub fn is_inner_class(cls: &java::lang::Class) -> bool {
		return cls != null && cls.getEnclosingClass() != null;
	}

	/// Tests whether the given {@code type} is a primitive or primitive wrapper ({@link Boolean}, {@link Byte},
	/// {@link Character}, {@link Short}, {@link Integer}, {@link Long}, {@link Double}, {@link Float}).
	/// @param type The class to query or null.
	/// @return true if the given {@code type} is a primitive or primitive wrapper ({@link Boolean}, {@link Byte},
	/// {@link Character}, {@link Short}, {@link Integer}, {@link Long}, {@link Double}, {@link Float}).
	/// @since 3.1
	pub fn is_primitive_or_wrapper(r#type: &java::lang::Class) -> bool {
		return r#type != null && r#type.isPrimitive() || crate::org::apache::commons::lang3::class_utils::ClassUtils::is_primitive_wrapper(r#type);
	}

	/// Tests whether the given {@code type} is a primitive wrapper ({@link Boolean}, {@link Byte}, {@link Character},
	/// {@link Short}, {@link Integer}, {@link Long}, {@link Double}, {@link Float}).
	/// @param type The class to query or null.
	/// @return true if the given {@code type} is a primitive wrapper ({@link Boolean}, {@link Byte}, {@link Character},
	/// {@link Short}, {@link Integer}, {@link Long}, {@link Double}, {@link Float}).
	/// @since 3.1
	pub fn is_primitive_wrapper(r#type: &java::lang::Class) -> bool {
		return crate::org::apache::commons::lang3::class_utils::WRAPPER_PRIMITIVE_MAP.containsKey(r#type);
	}

	/// Tests whether a {@link Class} is public.
	/// @param cls Class to test.
	/// @return {@code true} if {@code cls} is public.
	/// @since 3.13.0
	pub fn is_public(cls: &java::lang::Class) -> bool {
		return Modifier::isPublic(&cls.getModifiers());
	}

	/// Converts the specified array of primitive Class objects to an array of its corresponding wrapper Class objects.
	/// @param classes the class array to convert, may be null or empty.
	/// @return an array which contains for each given class, the wrapper class or the original class if class is not a primitive. {@code null} if null input.
	/// Empty array if an empty array passed in.
	/// @since 2.1
	pub fn primitives_to_wrappers(classes: &[java::lang::Class]) -> &[java::lang::Class] {
		if classes == null {
			unimplemented!();
		}
		if classes.length == 0 {
			return classes;
		}
		return ArrayUtils::set_all(&[None; classes.length], |i| crate::org::apache::commons::lang3::class_utils::ClassUtils::primitive_to_wrapper(classes[i]));
	}

	/// Converts the specified primitive Class object to its corresponding wrapper Class object.
	/// <p>
	/// NOTE: From v2.2, this method handles {@code Void.TYPE}, returning {@code Void.TYPE}.
	/// </p>
	/// @param cls the class to convert, may be null.
	/// @return the wrapper class for {@code cls} or {@code cls} if {@code cls} is not a primitive. {@code null} if null input.
	/// @since 2.1
	pub fn primitive_to_wrapper(cls: &java::lang::Class) -> java::lang::Class {
		return if cls != null && cls.isPrimitive() { crate::org::apache::commons::lang3::class_utils::PRIMITIVE_WRAPPER_MAP.get(cls) } else { cls };
	}

	/// Converts a class name to a JLS style class name.
	/// @param className the class name
	/// @return the converted name
	/// @throws NullPointerException if the className is null
	fn to_canonical_name(class_name: &java::lang::String) -> java::lang::String {
		let mut canonical_name: String = StringUtils::delete_whitespace(class_name);
		Objects::requireNonNull(canonical_name, "className");
		/* final */ let array_marker: String = "[]";
		if canonical_name.endsWith(array_marker) {
			/* final */ let class_name_buffer: StringBuilder = StringBuilder::new();
			while canonical_name.endsWith(array_marker) {
				canonical_name = canonical_name.substring(0, canonical_name.length() - 2);
				class_name_buffer.append("[");
			}
			/* final */ let abbreviation: String = crate::org::apache::commons::lang3::class_utils::ABBREVIATION_MAP.get(canonical_name);
			if abbreviation != null {
				class_name_buffer.append(abbreviation);
			} else {
				class_name_buffer.append("L").append(canonical_name).append(";");
			}
			canonical_name = class_name_buffer.toString();
		}
		return canonical_name;
	}

	/// Converts an array of {@link Object} in to an array of {@link Class} objects. If any of these objects is null, a null element will be inserted into the
	/// array.
	/// <p>
	/// This method returns {@code null} for a {@code null} input array.
	/// </p>
	/// @param array an {@link Object} array
	/// @return a {@link Class} array, {@code null} if null array input
	/// @since 2.4
	pub fn to_class(array: &[java::lang::Object]) -> &[java::lang::Class] {
		if array == null {
			unimplemented!();
		}
		if array.length == 0 {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_CLASS_ARRAY;
		}
		return ArrayUtils::set_all(&[None; array.length], |i| if array[i] == null { null } else { array[i].getClass() });
	}

	/// Decides if the part that was just copied to its destination location in the work array can be kept as it was copied
	/// or must be abbreviated. It must be kept when the part is the last one, which is the simple name of the class. In this
	/// case the {@code source} index, from where the characters are copied points one position after the last character,
	/// a.k.a. {@code source ==
	/// originalLength}
	/// <p>
	/// If the part is not the last one then it can be kept unabridged if the number of the characters copied so far plus the
	/// character that are to be copied is less than or equal to the desired length.
	/// </p>
	/// @param runAheadTarget the target index (where the characters were copied to) pointing after the last character copied
	/// when the current part was copied
	/// @param source the source index (where the characters were copied from) pointing after the last character copied when
	/// the current part was copied
	/// @param originalLength the original length of the class full name, which is abbreviated
	/// @param desiredLength the desired length of the abbreviated class name
	/// @return {@code true} if it can be kept in its original length {@code false} if the current part has to be abbreviated
	/// and
	fn use_full(run_ahead_target: i32, source: i32, original_length: i32, desired_length: i32) -> bool {
		return source >= original_length || run_ahead_target + original_length - source <= desired_length;
	}

	/// Converts the specified array of wrapper Class objects to an array of its corresponding primitive Class objects.
	/// <p>
	/// This method invokes {@code wrapperToPrimitive()} for each element of the passed in array.
	/// </p>
	/// @param classes the class array to convert, may be null or empty
	/// @return an array which contains for each given class, the primitive class or <strong>null</strong> if the original class is not a wrapper class.
	/// {@code null} if null input. Empty array if an empty array passed in.
	/// @see #wrapperToPrimitive(Class)
	/// @since 2.4
	pub fn wrappers_to_primitives(classes: &[java::lang::Class]) -> &[java::lang::Class] {
		if classes == null {
			unimplemented!();
		}
		if classes.length == 0 {
			return classes;
		}
		return ArrayUtils::set_all(&[None; classes.length], |i| crate::org::apache::commons::lang3::class_utils::ClassUtils::wrapper_to_primitive(classes[i]));
	}

	/// Converts the specified wrapper class to its corresponding primitive class.
	/// <p>
	/// This method is the counter part of {@code primitiveToWrapper()}. If the passed in class is a wrapper class for a
	/// primitive type, this primitive type will be returned (e.g. {@code Integer.TYPE} for {@code Integer.class}). For other
	/// classes, or if the parameter is <strong>null</strong>, the return value is <strong>null</strong>.
	/// </p>
	/// @param cls the class to convert, may be <strong>null</strong>
	/// @return the corresponding primitive type if {@code cls} is a wrapper class, <strong>null</strong> otherwise
	/// @see #primitiveToWrapper(Class)
	/// @since 2.4
	pub fn wrapper_to_primitive(cls: &java::lang::Class) -> java::lang::Class {
		return crate::org::apache::commons::lang3::class_utils::WRAPPER_PRIMITIVE_MAP.get(cls);
	}

	pub fn new() -> crate::org::apache::commons::lang3::class_utils::ClassUtils {
		let mut self_ = ClassUtils;
	// empty
		self_
	}
}

static COMPARATOR: java::util::Comparator = |o1, o2| Objects::compare(&crate::org::apache::commons::lang3::class_utils::ClassUtils::get_name(o1), &crate::org::apache::commons::lang3::class_utils::ClassUtils::get_name(o2), String::compareTo);

pub static PACKAGE_SEPARATOR: java::lang::String = String::valueOf(crate::org::apache::commons::lang3::class_utils::ClassUtils::PACKAGE_SEPARATOR_CHAR);

pub static INNER_CLASS_SEPARATOR: java::lang::String = String::valueOf(crate::org::apache::commons::lang3::class_utils::ClassUtils::INNER_CLASS_SEPARATOR_CHAR);

static NAME_PRIMITIVE_MAP: java::util::Map = HashMap::new();

static PRIMITIVE_WRAPPER_MAP: java::util::Map = HashMap::new();

static WRAPPER_PRIMITIVE_MAP: java::util::Map = HashMap::new();

static ABBREVIATION_MAP: java::util::Map;

static REVERSE_ABBREVIATION_MAP: java::util::Map;

/// Inclusivity literals for {@link #hierarchy(Class, Interfaces)}.
/// @since 3.2
pub enum Interfaces {
	Include,
	Exclude
}

struct Anon;

impl Anon {
	pub fn has_next(&self) -> bool {
		return next.get() != null;
	}

	pub fn next(&self) -> java::lang::Class {
		return next.getAndUpdate(Class::getSuperclass);
	}

	pub fn remove(&self) /* thrown(java.lang.UnsupportedOperationException) */ {
		return Err(UnsupportedOperationException::new());
	}
}

struct Anon_2;

impl Anon_2 {
	pub fn has_next(&self) -> bool {
		return interfaces.hasNext() || wrapped.hasNext();
	}

	pub fn next(&self) -> java::lang::Class {
		if interfaces.hasNext() {
			/* final */ let next_interface: Class = interfaces.next();
			seen_interfaces.add(next_interface);
			return next_interface;
		}
		/* final */ let next_superclass: Class = wrapped.next();
		/* final */ let current_interfaces: Set = LinkedHashSet::new();
		self.walkInterfaces(current_interfaces, next_superclass);
		interfaces = current_interfaces.iterator();
		return next_superclass;
	}

	pub fn remove(&self) /* thrown(java.lang.UnsupportedOperationException) */ {
		return Err(UnsupportedOperationException::new());
	}

	fn walk_interfaces(&self, add_to: &java::util::Set, c: &java::lang::Class) {
		for /* final */ iface in c.getInterfaces() {
			if !seen_interfaces.contains(iface) {
				add_to.add(iface);
			}
			self.walkInterfaces(add_to, iface);
		}
	}
}