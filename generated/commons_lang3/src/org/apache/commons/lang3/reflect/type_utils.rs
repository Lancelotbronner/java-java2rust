use java::lang::reflect::Array;
use java::lang::reflect::GenericArrayType;
use java::lang::reflect::GenericDeclaration;
use java::lang::reflect::ParameterizedType;
use java::lang::reflect::Type;
use java::lang::reflect::TypeVariable;
use java::lang::reflect::WildcardType;
use java::util::Arrays;
use java::util::Collection;
use java::util::Collections;
use java::util::HashMap;
use java::util::HashSet;
use java::util::List;
use java::util::Map;
use java::util::Objects;
use java::util::Set;
use java::util::TreeSet;
use crate::org::apache::commons::lang3::appendable_joiner::AppendableJoiner;
use crate::org::apache::commons::lang3::array_utils::ArrayUtils;
use crate::org::apache::commons::lang3::class_utils::ClassUtils;
use crate::org::apache::commons::lang3::object_utils::ObjectUtils;
use crate::org::apache::commons::lang3::validate::Validate;
use crate::org::apache::commons::lang3::builder::builder::Builder;

/// Utility methods focusing on type inspection, particularly with regard to generics.
/// @since 3.0
pub struct TypeUtils;

impl TypeUtils {
	/// Ampersand sign joiner.
	// @formatter:on
	/// Method classToString joiner.
	// @formatter:on
	/// Greater than and lesser than sign joiner.
	// @formatter:on
	fn any_to_string<T>(object: T) -> java::lang::String {
		return if java::lang::instance_of::<Type>(object) { crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::to_string(object as Type)? } else { object.toString() };
	}

	fn append_recursive_types(builder: &java::lang::StringBuilder, recursive_type_indexes: &[i32], argument_types: &[java::lang::reflect::Type]) /* thrown(java.io.IOException | java.lang.IndexOutOfBoundsException | org.apache.commons.lang3.exception.UncheckedException) */ {
		for i in 0..recursive_type_indexes.length {
			// toString() or SO
			crate::org::apache::commons::lang3::reflect::type_utils::GT_JOINER.join(builder, &argument_types[i].toString())?;
		}
		/* final */ let arguments_filtered: [Type; _] = ArrayUtils::remove_all(argument_types, recursive_type_indexes)?;
		if arguments_filtered.length > 0 {
			crate::org::apache::commons::lang3::reflect::type_utils::GT_JOINER.join(builder, arguments_filtered as [Object; _])?;
		}
	}

	/// Formats a {@link Class} as a {@link String}.
	/// @param cls {@link Class} to format.
	/// @return String.
	fn class_to_string<T>(cls: &java::lang::Class) -> java::lang::String {
		if cls.isArray() {
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::to_string(&cls.getComponentType())? + "[]";
		}
		if crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_cyclical(cls) {
			return cls.getSimpleName() + "(cycle)";
		}
		/* final */ let buf: StringBuilder = StringBuilder::new();
		if cls.getEnclosingClass() != null {
			buf.append(&crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::class_to_string(&cls.getEnclosingClass())?).append('.').append(&cls.getSimpleName());
		} else {
			buf.append(&cls.getName());
		}
		if cls.getTypeParameters().length > 0 {
			crate::org::apache::commons::lang3::reflect::type_utils::GT_JOINER.join(buf, cls.getTypeParameters() as [TypeVariable; _])?;
		}
		return buf.toString();
	}

	/// Tests, recursively, whether any of the type parameters associated with {@code type} are bound to variables.
	/// @param type the type to check for type variables.
	/// @return boolean.
	/// @since 3.2
	pub fn contains_type_variables(r#type: &java::lang::reflect::Type) -> bool {
		if java::lang::instance_of::<TypeVariable>(r#type) {
			return true;
		}
		if java::lang::instance_of::<Class>(r#type) {
			return (r#type as Class).getTypeParameters().length > 0;
		}
		if java::lang::instance_of::<ParameterizedType>(r#type) {
			for /* final */ arg in (r#type as ParameterizedType).getActualTypeArguments() {
				if crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::contains_type_variables(arg) {
					return true;
				}
			}
			return false;
		}
		if java::lang::instance_of::<WildcardType>(r#type) {
			/* final */ let wild: WildcardType = r#type as WildcardType;
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::contains_type_variables(crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_implicit_lower_bounds(wild)[0]) || crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::contains_type_variables(crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_implicit_upper_bounds(wild)[0]);
		}
		if java::lang::instance_of::<GenericArrayType>(r#type) {
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::contains_type_variables(&(r#type as GenericArrayType).getGenericComponentType());
		}
		return false;
	}

	fn contains_variable_type_same_parametrized_type_bound(type_variable: &java::lang::reflect::TypeVariable, parameterized_type: &java::lang::reflect::ParameterizedType) -> bool {
		return ArrayUtils::contains(&type_variable.getBounds(), parameterized_type);
	}

	/// Tries to determine the type arguments of a class/interface based on a super parameterized type's type arguments. This method is the inverse of
	/// {@link #getTypeArguments(Type, Class)} which gets a class/interface's type arguments based on a subtype. It is far more limited in determining the type
	/// arguments for the subject class's type variables in that it can only determine those parameters that map from the subject {@link Class} object to the
	/// supertype.
	/// <p>
	/// Example: {@link java.util.TreeSet TreeSet} sets its parameter as the parameter for {@link java.util.NavigableSet NavigableSet}, which in turn sets the
	/// parameter of {@link java.util.SortedSet}, which in turn sets the parameter of {@link Set}, which in turn sets the parameter of
	/// {@link java.util.Collection}, which in turn sets the parameter of {@link Iterable}. Since {@link TreeSet}'s parameter maps (indirectly) to
	/// {@link Iterable}'s parameter, it will be able to determine that based on the super type {@code Iterable<? extends
	/// Map<Integer, ? extends Collection<?>>>}, the parameter of {@link TreeSet} is {@code ? extends Map<Integer, ? extends
	/// Collection<?>>}.
	/// </p>
	/// @param cls                    the class whose type parameters are to be determined, not {@code null}.
	/// @param superParameterizedType the super type from which {@code cls}'s type arguments are to be determined, not {@code null}.
	/// @return a {@link Map} of the type assignments that could be determined for the type variables in each type in the inheritance hierarchy from {@code type}
	/// to {@code toClass} inclusive.
	/// @throws NullPointerException if either {@code cls} or {@code superParameterizedType} is {@code null}.
	pub fn determine_type_arguments(cls: &java::lang::Class, super_parameterized_type: &java::lang::reflect::ParameterizedType) -> java::util::Map {
		Objects::requireNonNull(cls, "cls");
		Objects::requireNonNull(super_parameterized_type, "superParameterizedType");
		/* final */ let super_class: Class = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_raw_type(super_parameterized_type)?;
		// compatibility check
		if !crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(cls, super_class) {
			unimplemented!();
		}
		if cls.equals(super_class) {
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_type_arguments(super_parameterized_type, super_class, null);
		}
		// get the next class in the inheritance hierarchy
		/* final */ let mid_type: Type = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_closest_parent_type(cls, super_class)?;
		// can only be a class or a parameterized type
		if java::lang::instance_of::<Class>(mid_type) {
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::determine_type_arguments(mid_type as Class, super_parameterized_type)?;
		}
		/* final */ let mid_parameterized_type: ParameterizedType = mid_type as ParameterizedType;
		/* final */ let mid_class: Class = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_raw_type(mid_parameterized_type)?;
		// get the type variables of the mid class that map to the type
		// arguments of the super class
		/* final */ let type_var_assigns: Map = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::determine_type_arguments(mid_class, super_parameterized_type)?;
		// map the arguments of the mid type to the class type variables
		crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::map_type_variables_to_arguments(cls, mid_parameterized_type, type_var_assigns);
		return type_var_assigns;
	}

	/// Tests whether {@code t} equals {@code a}.
	/// @param genericArrayType LHS.
	/// @param type             RHS.
	/// @return boolean.
	fn equals(generic_array_type: &java::lang::reflect::GenericArrayType, r#type: &java::lang::reflect::Type) -> bool {
		return java::lang::instance_of::<GenericArrayType>(r#type) && crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::equals(&generic_array_type.getGenericComponentType(), &(r#type as GenericArrayType).getGenericComponentType());
	}

	/// Tests whether {@code t} equals {@code p}.
	/// @param parameterizedType LHS.
	/// @param type              RHS.
	/// @return boolean.
	fn equals(parameterized_type: &java::lang::reflect::ParameterizedType, r#type: &java::lang::reflect::Type) -> bool {
		if java::lang::instance_of::<ParameterizedType>(r#type) {
			/* final */ let other: ParameterizedType = r#type as ParameterizedType;
			if crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::equals(&parameterized_type.getRawType(), &other.getRawType()) && crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::equals(&parameterized_type.getOwnerType(), &other.getOwnerType()) {
				return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::equals(&parameterized_type.getActualTypeArguments(), &other.getActualTypeArguments());
			}
		}
		return false;
	}

	/// Tests equality of types.
	/// @param type1 the first type.
	/// @param type2 the second type.
	/// @return boolean.
	/// @since 3.2
	pub fn equals(type1: &java::lang::reflect::Type, type2: &java::lang::reflect::Type) -> bool {
		if Objects::equals(type1, type2) {
			return true;
		}
		if java::lang::instance_of::<ParameterizedType>(type1) {
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::equals(type1 as ParameterizedType, type2);
		}
		if java::lang::instance_of::<GenericArrayType>(type1) {
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::equals(type1 as GenericArrayType, type2);
		}
		if java::lang::instance_of::<WildcardType>(type1) {
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::equals(type1 as WildcardType, type2);
		}
		return false;
	}

	/// Tests whether {@code t1} equals {@code t2}.
	/// @param type1 LHS.
	/// @param type2 RHS.
	/// @return boolean.
	fn equals(type1: &[java::lang::reflect::Type], type2: &[java::lang::reflect::Type]) -> bool {
		if type1.length == type2.length {
			for i in 0..type1.length {
				if !crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::equals(type1[i], type2[i]) {
					return false;
				}
			}
			return true;
		}
		return false;
	}

	/// Tests whether {@code t} equals {@code w}.
	/// @param wildcardType LHS.
	/// @param type         RHS.
	/// @return boolean.
	fn equals(wildcard_type: &java::lang::reflect::WildcardType, r#type: &java::lang::reflect::Type) -> bool {
		if java::lang::instance_of::<WildcardType>(r#type) {
			/* final */ let other: WildcardType = r#type as WildcardType;
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::equals(&crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_implicit_lower_bounds(wildcard_type), &crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_implicit_lower_bounds(other)) && crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::equals(&crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_implicit_upper_bounds(wildcard_type), &crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_implicit_upper_bounds(other));
		}
		return false;
	}

	/// Helper method to establish the formal parameters for a parameterized type.
	/// @param mappings  map containing the assignments.
	/// @param variables expected map keys.
	/// @return array of map values corresponding to specified keys.
	fn extract_type_arguments_from(mappings: &java::util::Map, variables: &[java::lang::reflect::TypeVariable]) -> &[java::lang::reflect::Type] {
		/* final */ let result: [Option<Type>; variables.length] = [None; variables.length];
		let mut index: i32 = 0;
		for /* final */ var in variables {
			Validate::is_true(&mappings.containsKey(var), || String::format("missing argument mapping for %s", &crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::to_string(var)?))?;
			result[{ let index_ = index; index += 1; index_ }] = mappings.get(var);
		}
		return result;
	}

	fn find_recursive_types(parameterized_type: &java::lang::reflect::ParameterizedType) -> &[i32] {
		/* final */ let filtered_argument_types: [Type; _] = Arrays::copyOf(&parameterized_type.getActualTypeArguments(), parameterized_type.getActualTypeArguments().length);
		let mut indexes_to_remove;
		for i in 0..filtered_argument_types.length {
			if java::lang::instance_of::<TypeVariable>(filtered_argument_types[i]) && crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::contains_variable_type_same_parametrized_type_bound(filtered_argument_types[i] as TypeVariable, parameterized_type) {
				indexes_to_remove = ArrayUtils::add(indexes_to_remove, i);
			}
		}
		return indexes_to_remove;
	}

	/// Creates a generic array type instance.
	/// @param componentType the type of the elements of the array. For example the component type of {@code boolean[]} is {@code boolean}.
	/// @return {@link GenericArrayType}.
	/// @since 3.2
	pub fn generic_array_type(component_type: &java::lang::reflect::Type) -> java::lang::reflect::GenericArrayType {
		return GenericArrayTypeImpl::new(&Objects::requireNonNull(component_type, "componentType"));
	}

	/// Formats a {@link GenericArrayType} as a {@link String}.
	/// @param genericArrayType {@link GenericArrayType} to format.
	/// @return String.
	fn generic_array_type_to_string(generic_array_type: &java::lang::reflect::GenericArrayType) -> java::lang::String {
		return String::format("%s[]", &crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::to_string(&generic_array_type.getGenericComponentType())?);
	}

	/// Gets the array component type of {@code type}.
	/// @param type the type to be checked.
	/// @return component type or null if type is not an array type.
	pub fn get_array_component_type(r#type: &java::lang::reflect::Type) -> java::lang::reflect::Type {
		if java::lang::instance_of::<Class>(r#type) {
			/* final */ let cls: Class = r#type as Class;
			return if cls.isArray() { cls.getComponentType() } else { null };
		}
		if java::lang::instance_of::<GenericArrayType>(r#type) {
			return (r#type as GenericArrayType).getGenericComponentType();
		}
		unimplemented!();
	}

	/// Gets the closest parent type to the super class specified by {@code superClass}.
	/// @param cls        the class in question.
	/// @param superClass the super class.
	/// @return the closes parent type.
	fn get_closest_parent_type(cls: &java::lang::Class, super_class: &java::lang::Class) -> java::lang::reflect::Type {
		// only look at the interfaces if the super class is also an interface
		if super_class.isInterface() {
			// get the generic interfaces of the subject class
			/* final */ let interface_types: [Type; _] = cls.getGenericInterfaces();
			// will hold the best generic interface match found
			let mut generic_interface: Type = null;
			// find the interface closest to the super class
			for /* final */ mid_type in interface_types {
				/* final */ let mut mid_class: Class;
				if java::lang::instance_of::<ParameterizedType>(mid_type) {
					mid_class = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_raw_type(mid_type as ParameterizedType)?;
				} else if java::lang::instance_of::<Class>(mid_type) {
					mid_class = mid_type as Class;
				} else {
					return Err(IllegalStateException::new("Unexpected generic interface type found: " + mid_type));
				}
				// than the previously found match
				if crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(mid_class, super_class) && crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(generic_interface, mid_class as Type) {
					generic_interface = mid_type;
				}
			}
			// found a match?
			if generic_interface != null {
				return generic_interface;
			}
		}
		// super class has to be one, instead
		return cls.getGenericSuperclass();
	}

	/// Gets an array containing the sole type of {@link Object} if {@link TypeVariable#getBounds()} returns an empty array. Otherwise, it returns the result of
	/// {@link TypeVariable#getBounds()} passed into {@link #normalizeUpperBounds}.
	/// @param typeVariable the subject type variable, not {@code null}.
	/// @return a non-empty array containing the bounds of the type variable, which could be {@link Object}.
	/// @throws NullPointerException if {@code typeVariable} is {@code null}.
	pub fn get_implicit_bounds(type_variable: &java::lang::reflect::TypeVariable) -> &[java::lang::reflect::Type] {
		return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::normalize_upper_to_object(&Objects::requireNonNull(type_variable, "typeVariable").getBounds());
	}

	/// Gets an array containing a single value of {@code null} if {@link WildcardType#getLowerBounds()} returns an empty array. Otherwise, it returns the result
	/// of {@link WildcardType#getLowerBounds()}.
	/// @param wildcardType the subject wildcard type, not {@code null}.
	/// @return a non-empty array containing the lower bounds of the wildcard type, which could be null.
	/// @throws NullPointerException if {@code wildcardType} is {@code null}.
	pub fn get_implicit_lower_bounds(wildcard_type: &java::lang::reflect::WildcardType) -> &[java::lang::reflect::Type] {
		Objects::requireNonNull(wildcard_type, "wildcardType");
		/* final */ let bounds: [Type; _] = wildcard_type.getLowerBounds();
		return if bounds.length == 0 { &[null] } else { bounds };
	}

	/// Gets an array containing the sole value of {@link Object} if {@link WildcardType#getUpperBounds()} returns an empty array. Otherwise, it returns the
	/// result of {@link WildcardType#getUpperBounds()} passed into {@link #normalizeUpperBounds}.
	/// @param wildcardType the subject wildcard type, not {@code null}.
	/// @return a non-empty array containing the upper bounds of the wildcard type.
	/// @throws NullPointerException if {@code wildcardType} is {@code null}.
	pub fn get_implicit_upper_bounds(wildcard_type: &java::lang::reflect::WildcardType) -> &[java::lang::reflect::Type] {
		return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::normalize_upper_to_object(&Objects::requireNonNull(wildcard_type, "wildcardType").getUpperBounds());
	}

	/// Transforms the passed in type to a {@link Class} object. Type-checking method of convenience.
	/// @param parameterizedType the type to be converted.
	/// @return the corresponding {@link Class} object.
	/// @throws IllegalStateException if the conversion fails.
	fn get_raw_type(parameterized_type: &java::lang::reflect::ParameterizedType) -> java::lang::Class {
		/* final */ let raw_type: Type = parameterized_type.getRawType();
		// rarely a bad idea.
		if !(java::lang::instance_of::<Class>(raw_type)) {
			return Err(IllegalStateException::new("Type of rawType: " + raw_type));
		}
		return raw_type as Class;
	}

	/// Gets the raw type of a Java type, given its context. Primarily for use with {@link TypeVariable}s and {@link GenericArrayType}s, or when you do not know
	/// the runtime type of {@code type}: if you know you have a {@link Class} instance, it is already raw; if you know you have a {@link ParameterizedType}, its
	/// raw type is only a method call away.
	/// @param type          to resolve.
	/// @param assigningType type to be resolved against.
	/// @return the resolved {@link Class} object or {@code null} if the type could not be resolved.
	pub fn get_raw_type(r#type: &java::lang::reflect::Type, assigning_type: &java::lang::reflect::Type) -> java::lang::Class {
		if java::lang::instance_of::<Class>(r#type) {
			// it is raw, no problem
			return r#type as Class;
		}
		if java::lang::instance_of::<ParameterizedType>(r#type) {
			// simple enough to get the raw type of a ParameterizedType
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_raw_type(r#type as ParameterizedType)?;
		}
		if java::lang::instance_of::<TypeVariable>(r#type) {
			if assigning_type == null {
				unimplemented!();
			}
			// get the entity declaring this type variable
			/* final */ let generic_declaration: Object = (r#type as TypeVariable).getGenericDeclaration();
			// variable
			if !(java::lang::instance_of::<Class>(generic_declaration)) {
				unimplemented!();
			}
			// get the type arguments for the declaring class/interface based
			// on the enclosing type
			/* final */ let type_var_assigns: Map = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_type_arguments(assigning_type, generic_declaration as Class);
			// declaring type
			if type_var_assigns == null {
				unimplemented!();
			}
			// get the argument assigned to this type variable
			/* final */ let type_argument: Type = type_var_assigns.get(r#type);
			if type_argument == null {
				unimplemented!();
			}
			// get the argument for this type variable
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_raw_type(type_argument, assigning_type)?;
		}
		if java::lang::instance_of::<GenericArrayType>(r#type) {
			// get raw component type
			/* final */ let raw_component_type: Class = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_raw_type(&(r#type as GenericArrayType).getGenericComponentType(), assigning_type)?;
			// create array type from raw component type and return its class
			return if raw_component_type != null { Array::newInstance(raw_component_type, 0).getClass() } else { null };
		}
		// (hand-waving) this is not the method you're looking for
		if java::lang::instance_of::<WildcardType>(r#type) {
			unimplemented!();
		}
		return Err(IllegalArgumentException::new("unknown type: " + r#type));
	}

	/// Gets a map of the type arguments of a class in the context of {@code toClass}.
	/// @param cls               the class in question.
	/// @param toClass           the context class.
	/// @param subtypeVarAssigns a map with type variables.
	/// @return the {@link Map} with type arguments.
	fn get_type_arguments(cls: &mut java::lang::Class, to_class: &java::lang::Class, subtype_var_assigns: &java::util::Map) -> java::util::Map {
		// make sure they're assignable
		if !crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(cls, to_class) {
			unimplemented!();
		}
		// can't work with primitives
		if cls.isPrimitive() {
			// both classes are primitives?
			if to_class.isPrimitive() {
				// harvested with these two types.
				return HashMap::new();
			}
			// work with wrapper the wrapper class instead of the primitive
			cls = ClassUtils::primitive_to_wrapper(cls);
		}
		// create a copy of the incoming map, or an empty one if it's null
		/* final */ let type_var_assigns: HashMap = if subtype_var_assigns == null { HashMap::new() } else { HashMap::new(subtype_var_assigns) };
		// has target class been reached?
		if to_class.equals(cls) {
			return type_var_assigns;
		}
		// walk the inheritance hierarchy until the target class is reached
		return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_type_arguments(&crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_closest_parent_type(cls, to_class)?, to_class, type_var_assigns);
	}

	/// Gets all the type arguments for this parameterized type including owner hierarchy arguments such as {@code Outer<K, V>.Inner<T>.DeepInner<E>} . The
	/// arguments are returned in a {@link Map} specifying the argument type for each {@link TypeVariable}.
	/// @param type specifies the subject parameterized type from which to harvest the parameters.
	/// @return a {@link Map} of the type arguments to their respective type variables.
	pub fn get_type_arguments(r#type: &java::lang::reflect::ParameterizedType) -> java::util::Map {
		return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_type_arguments(r#type, &crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_raw_type(r#type)?, null);
	}

	/// Gets a map of the type arguments of a parameterized type in the context of {@code toClass}.
	/// @param parameterizedType the parameterized type.
	/// @param toClass           the class.
	/// @param subtypeVarAssigns a map with type variables.
	/// @return the {@link Map} with type arguments.
	fn get_type_arguments(parameterized_type: &java::lang::reflect::ParameterizedType, to_class: &java::lang::Class, subtype_var_assigns: &java::util::Map) -> java::util::Map {
		/* final */ let cls: Class = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_raw_type(parameterized_type)?;
		// make sure they're assignable
		if !crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(cls, to_class) {
			unimplemented!();
		}
		/* final */ let owner_type: Type = parameterized_type.getOwnerType();
		/* final */ let mut type_var_assigns: Map;
		if java::lang::instance_of::<ParameterizedType>(owner_type) {
			// get the owner type arguments first
			/* final */ let parameterized_owner_type: ParameterizedType = owner_type as ParameterizedType;
			type_var_assigns = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_type_arguments(parameterized_owner_type, &crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_raw_type(parameterized_owner_type)?, subtype_var_assigns)?;
		} else {
			// no owner, prep the type variable assignments map
			type_var_assigns = if subtype_var_assigns == null { HashMap::new() } else { HashMap::new(subtype_var_assigns) };
		}
		// get the subject parameterized type's arguments
		/* final */ let type_args: [Type; _] = parameterized_type.getActualTypeArguments();
		// and get the corresponding type variables from the raw class
		/* final */ let type_params: [TypeVariable; _] = cls.getTypeParameters();
		// map the arguments to their respective type variables
		for i in 0..type_params.length {
			/* final */ let type_arg: Type = type_args[i];
			type_var_assigns.put(type_params[i], &type_var_assigns.getOrDefault(type_arg, type_arg));
		}
		if to_class.equals(cls) {
			// target class has been reached. Done.
			return type_var_assigns;
		}
		// walk the inheritance hierarchy until the target class is reached
		return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_type_arguments(&crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_closest_parent_type(cls, to_class)?, to_class, type_var_assigns)?;
	}

	/// Gets the type arguments of a class/interface based on a subtype. For instance, this method will determine that both of the parameters for the interface
	/// {@link Map} are {@link Object} for the subtype {@link java.util.Properties Properties} even though the subtype does not directly implement the
	/// {@link Map} interface.
	/// <p>
	/// This method returns {@code null} if {@code type} is not assignable to {@code toClass}. It returns an empty map if none of the classes or interfaces in
	/// its inheritance hierarchy specify any type arguments.
	/// </p>
	/// <p>
	/// A side effect of this method is that it also retrieves the type arguments for the classes and interfaces that are part of the hierarchy between
	/// {@code type} and {@code toClass}. So with the above example, this method will also determine that the type arguments for {@link java.util.Hashtable
	/// Hashtable} are also both {@link Object}. In cases where the interface specified by {@code toClass} is (indirectly) implemented more than once (e.g. where
	/// {@code toClass} specifies the interface {@link Iterable Iterable} and {@code type} specifies a parameterized type that implements both
	/// {@link java.util.Set Set} and {@link java.util.Collection Collection}), this method will look at the inheritance hierarchy of only one of the
	/// implementations/subclasses; the first interface encountered that isn't a subinterface to one of the others in the {@code type} to {@code toClass}
	/// hierarchy.
	/// </p>
	/// @param type    the type from which to determine the type parameters of {@code toClass}
	/// @param toClass the class whose type parameters are to be determined based on the subtype {@code type}
	/// @return a {@link Map} of the type assignments for the type variables in each type in the inheritance hierarchy from {@code type} to {@code toClass}
	/// inclusive.
	pub fn get_type_arguments(r#type: &java::lang::reflect::Type, to_class: &java::lang::Class) -> java::util::Map {
		return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_type_arguments(r#type, to_class, null)?;
	}

	/// Gets a map of the type arguments of {@code type} in the context of {@code toClass}.
	/// @param type              the type in question.
	/// @param toClass           the class.
	/// @param subtypeVarAssigns a map with type variables.
	/// @return the {@link Map} with type arguments.
	fn get_type_arguments(r#type: &java::lang::reflect::Type, to_class: &java::lang::Class, subtype_var_assigns: &java::util::Map) -> java::util::Map {
		if java::lang::instance_of::<Class>(r#type) {
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_type_arguments(r#type as Class, to_class, subtype_var_assigns)?;
		}
		if java::lang::instance_of::<ParameterizedType>(r#type) {
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_type_arguments(r#type as ParameterizedType, to_class, subtype_var_assigns)?;
		}
		if java::lang::instance_of::<GenericArrayType>(r#type) {
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_type_arguments(&(r#type as GenericArrayType).getGenericComponentType(), if to_class.isArray() { to_class.getComponentType() } else { to_class }, subtype_var_assigns)?;
		}
		// return null?
		if java::lang::instance_of::<WildcardType>(r#type) {
			for /* final */ bound in crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_implicit_upper_bounds(r#type as WildcardType) {
				// find the first bound that is assignable to the target class
				if crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(bound, to_class) {
					return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_type_arguments(bound, to_class, subtype_var_assigns)?;
				}
			}
			unimplemented!();
		}
		if java::lang::instance_of::<TypeVariable>(r#type) {
			for /* final */ bound in crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_implicit_bounds(r#type as TypeVariable) {
				// find the first bound that is assignable to the target class
				if crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(bound, to_class) {
					return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_type_arguments(bound, to_class, subtype_var_assigns)?;
				}
			}
			unimplemented!();
		}
		return Err(IllegalStateException::new("found an unhandled type: " + r#type));
	}

	/// Tests whether the specified type denotes an array type.
	/// @param type the type to be checked.
	/// @return {@code true} if {@code type} is an array class or a {@link GenericArrayType}.
	pub fn is_array_type(r#type: &java::lang::reflect::Type) -> bool {
		return java::lang::instance_of::<GenericArrayType>(r#type) || java::lang::instance_of::<Class>(r#type) && (r#type as Class).isArray();
	}

	/// Tests if the subject type may be implicitly cast to the target class following the Java generics rules.
	/// @param type    the subject type to be assigned to the target type.
	/// @param toClass the target class.
	/// @return {@code true} if {@code type} is assignable to {@code toClass}.
	fn is_assignable(r#type: &java::lang::reflect::Type, to_class: &java::lang::Class) -> bool {
		if r#type == null {
			// consistency with ClassUtils.isAssignable() behavior
			return to_class == null || !to_class.isPrimitive();
		}
		// would have cause the previous to return true
		if to_class == null {
			return false;
		}
		// all types are assignable to themselves
		if to_class.equals(r#type) {
			return true;
		}
		if java::lang::instance_of::<Class>(r#type) {
			// just comparing two classes
			return ClassUtils::is_assignable(r#type as Class, to_class);
		}
		if java::lang::instance_of::<ParameterizedType>(r#type) {
			// only have to compare the raw type to the class
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(&crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_raw_type(r#type as ParameterizedType)?, to_class);
		}
		// *
		if java::lang::instance_of::<TypeVariable>(r#type) {
			// type is assignable to the class.
			for /* final */ bound in (r#type as TypeVariable).getBounds() {
				if crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(bound, to_class) {
					return true;
				}
			}
			return false;
		}
		// are class Object and array classes
		if java::lang::instance_of::<GenericArrayType>(r#type) {
			return to_class.equals(java::lang::class_of::<Object>()) || to_class.isArray() && crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(&(r#type as GenericArrayType).getGenericComponentType(), &to_class.getComponentType());
		}
		// "? super Object" would be assignable to Object)
		if java::lang::instance_of::<WildcardType>(r#type) {
			return false;
		}
		return Err(IllegalStateException::new("found an unhandled type: " + r#type));
	}

	/// Tests if the subject type may be implicitly cast to the target generic array type following the Java generics rules.
	/// @param type               the subject type to be assigned to the target type.
	/// @param toGenericArrayType the target generic array type.
	/// @param typeVarAssigns     a map with type variables.
	/// @return {@code true} if {@code type} is assignable to {@code toGenericArrayType}.
	fn is_assignable(r#type: &java::lang::reflect::Type, to_generic_array_type: &java::lang::reflect::GenericArrayType, type_var_assigns: &java::util::Map) -> bool {
		if r#type == null {
			return true;
		}
		// would have cause the previous to return true
		if to_generic_array_type == null {
			return false;
		}
		// all types are assignable to themselves
		if to_generic_array_type.equals(r#type) {
			return true;
		}
		/* final */ let to_component_type: Type = to_generic_array_type.getGenericComponentType();
		if java::lang::instance_of::<Class>(r#type) {
			/* final */ let cls: Class = r#type as Class;
			// compare the component types
			return cls.isArray() && crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(&cls.getComponentType(), to_component_type, type_var_assigns);
		}
		if java::lang::instance_of::<GenericArrayType>(r#type) {
			// compare the component types
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(&(r#type as GenericArrayType).getGenericComponentType(), to_component_type, type_var_assigns);
		}
		if java::lang::instance_of::<WildcardType>(r#type) {
			// so long as one of the upper bounds is assignable, it's good
			for /* final */ bound in crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_implicit_upper_bounds(r#type as WildcardType) {
				if crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(bound, to_generic_array_type) {
					return true;
				}
			}
			return false;
		}
		if java::lang::instance_of::<TypeVariable>(r#type) {
			// type variables cannot specify arrays as bounds.
			for /* final */ bound in crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_implicit_bounds(r#type as TypeVariable) {
				if crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(bound, to_generic_array_type) {
					return true;
				}
			}
			return false;
		}
		if java::lang::instance_of::<ParameterizedType>(r#type) {
			// Collection[]< ? extends String > collection;
			return false;
		}
		return Err(IllegalStateException::new("found an unhandled type: " + r#type));
	}

	/// Tests if the subject type may be implicitly cast to the target parameterized type following the Java generics rules.
	/// @param type                the subject type to be assigned to the target type.
	/// @param toParameterizedType the target parameterized type.
	/// @param typeVarAssigns      a map with type variables.
	/// @return {@code true} if {@code type} is assignable to {@code toType}.
	fn is_assignable(r#type: &java::lang::reflect::Type, to_parameterized_type: &java::lang::reflect::ParameterizedType, type_var_assigns: &java::util::Map) -> bool {
		if r#type == null {
			return true;
		}
		// would have cause the previous to return true
		if to_parameterized_type == null {
			return false;
		}
		// cannot cast an array type to a parameterized type.
		if java::lang::instance_of::<GenericArrayType>(r#type) {
			return false;
		}
		// all types are assignable to themselves
		if to_parameterized_type.equals(r#type) {
			return true;
		}
		// get the target type's raw type
		/* final */ let to_class: Class = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_raw_type(to_parameterized_type)?;
		// get the subject type's type arguments including owner type arguments
		// and supertype arguments up to and including the target class.
		/* final */ let from_type_var_assigns: Map = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_type_arguments(r#type, to_class, null)?;
		// null means the two types are not compatible
		if from_type_var_assigns == null {
			return false;
		}
		// to parameterized types.
		if from_type_var_assigns.isEmpty() {
			return true;
		}
		// get the target type's type arguments including owner type arguments
		/* final */ let to_type_var_assigns: Map = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_type_arguments(to_parameterized_type, to_class, type_var_assigns)?;
		// now to check each type argument
		for /* final */ var in to_type_var_assigns.keySet() {
			/* final */ let to_type_arg: Type = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::unroll_variable_assignments(var, to_type_var_assigns);
			/* final */ let from_type_arg: Type = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::unroll_variable_assignments(var, from_type_var_assigns);
			if to_type_arg == null && java::lang::instance_of::<Class>(from_type_arg) {
				continue;
			}
			// parameters of the target type.
			if from_type_arg != null && to_type_arg != null && !to_type_arg.equals(from_type_arg) && !(java::lang::instance_of::<WildcardType>(to_type_arg) && crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(from_type_arg, to_type_arg, type_var_assigns)) {
				return false;
			}
		}
		return true;
	}

	/// Tests if the subject type may be implicitly cast to the target type following the Java generics rules. If both types are {@link Class} objects, the
	/// method returns the result of {@link ClassUtils#isAssignable(Class, Class)}.
	/// @param type   the subject type to be assigned to the target type.
	/// @param toType the target type.
	/// @return {@code true} if {@code type} is assignable to {@code toType}.
	pub fn is_assignable(r#type: &java::lang::reflect::Type, to_type: &java::lang::reflect::Type) -> bool {
		return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(r#type, to_type, null);
	}

	/// Tests if the subject type may be implicitly cast to the target type following the Java generics rules.
	/// @param type           the subject type to be assigned to the target type.
	/// @param toType         the target type.
	/// @param typeVarAssigns optional map of type variable assignments.
	/// @return {@code true} if {@code type} is assignable to {@code toType}.
	fn is_assignable(r#type: &java::lang::reflect::Type, to_type: &java::lang::reflect::Type, type_var_assigns: &java::util::Map) -> bool {
		if to_type == null || java::lang::instance_of::<Class>(to_type) {
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(r#type, to_type as Class)?;
		}
		if java::lang::instance_of::<ParameterizedType>(to_type) {
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(r#type, to_type as ParameterizedType, type_var_assigns);
		}
		if java::lang::instance_of::<GenericArrayType>(to_type) {
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(r#type, to_type as GenericArrayType, type_var_assigns);
		}
		if java::lang::instance_of::<WildcardType>(to_type) {
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(r#type, to_type as WildcardType, type_var_assigns);
		}
		if java::lang::instance_of::<TypeVariable>(to_type) {
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(r#type, to_type as TypeVariable, type_var_assigns);
		}
		return Err(IllegalStateException::new("found an unhandled type: " + to_type));
	}

	/// Tests if the subject type may be implicitly cast to the target type variable following the Java generics rules.
	/// @param type           the subject type to be assigned to the target type.
	/// @param toTypeVariable the target type variable.
	/// @param typeVarAssigns a map with type variables.
	/// @return {@code true} if {@code type} is assignable to {@code toTypeVariable}.
	fn is_assignable(r#type: &java::lang::reflect::Type, to_type_variable: &java::lang::reflect::TypeVariable, type_var_assigns: &java::util::Map) -> bool {
		if r#type == null {
			return true;
		}
		// would have cause the previous to return true
		if to_type_variable == null {
			return false;
		}
		// all types are assignable to themselves
		if to_type_variable.equals(r#type) {
			return true;
		}
		if java::lang::instance_of::<TypeVariable>(r#type) {
			// a type variable is assignable to another type variable, if
			// and only if the former is the latter, extends the latter, or
			// is otherwise a descendant of the latter.
			/* final */ let bounds: [Type; _] = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_implicit_bounds(r#type as TypeVariable);
			for /* final */ bound in bounds {
				if crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(bound, to_type_variable, type_var_assigns) {
					return true;
				}
			}
		}
		if java::lang::instance_of::<Class>(r#type) || java::lang::instance_of::<ParameterizedType>(r#type) || java::lang::instance_of::<GenericArrayType>(r#type) || java::lang::instance_of::<WildcardType>(r#type) {
			return false;
		}
		return Err(IllegalStateException::new("found an unhandled type: " + r#type));
	}

	/// Tests if the subject type may be implicitly cast to the target wildcard type following the Java generics rules.
	/// @param type           the subject type to be assigned to the target type.
	/// @param toWildcardType the target wildcard type.
	/// @param typeVarAssigns a map with type variables.
	/// @return {@code true} if {@code type} is assignable to {@code toWildcardType}.
	fn is_assignable(r#type: &java::lang::reflect::Type, to_wildcard_type: &java::lang::reflect::WildcardType, type_var_assigns: &java::util::Map) -> bool {
		if r#type == null {
			return true;
		}
		// would have cause the previous to return true
		if to_wildcard_type == null {
			return false;
		}
		// all types are assignable to themselves
		if to_wildcard_type.equals(r#type) {
			return true;
		}
		/* final */ let to_upper_bounds: [Type; _] = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_implicit_upper_bounds(to_wildcard_type);
		/* final */ let to_lower_bounds: [Type; _] = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_implicit_lower_bounds(to_wildcard_type);
		if java::lang::instance_of::<WildcardType>(r#type) {
			/* final */ let wildcard_type: WildcardType = r#type as WildcardType;
			/* final */ let upper_bounds: [Type; _] = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_implicit_upper_bounds(wildcard_type);
			/* final */ let lower_bounds: [Type; _] = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_implicit_lower_bounds(wildcard_type);
			for to_bound in to_upper_bounds {
				// if there are assignments for unresolved type variables,
				// now's the time to substitute them.
				to_bound = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::substitute_type_variables(to_bound, type_var_assigns)?;
				// upper bound of the target type
				for /* final */ bound in upper_bounds {
					if !crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(bound, to_bound, type_var_assigns)? {
						return false;
					}
				}
			}
			for to_bound in to_lower_bounds {
				// if there are assignments for unresolved type variables,
				// now's the time to substitute them.
				to_bound = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::substitute_type_variables(to_bound, type_var_assigns)?;
				// lower bound of the subject type
				for /* final */ bound in lower_bounds {
					if !crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(to_bound, bound, type_var_assigns)? {
						return false;
					}
				}
			}
			return true;
		}
		for /* final */ to_bound in to_upper_bounds {
			// now's the time to substitute them.
			if !crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(r#type, &crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::substitute_type_variables(to_bound, type_var_assigns)?, type_var_assigns)? {
				return false;
			}
		}
		for /* final */ to_bound in to_lower_bounds {
			// now's the time to substitute them.
			if !crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(&crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::substitute_type_variables(to_bound, type_var_assigns)?, r#type, type_var_assigns)? {
				return false;
			}
		}
		return true;
	}

	/// Tests whether the class contains a cyclical reference in the qualified name of a class. If any of the type parameters of A class is extending X class
	/// which is in scope of A class, then it forms cycle.
	/// @param cls the class to test.
	/// @return whether the class contains a cyclical reference.
	fn is_cyclical(cls: &java::lang::Class) -> bool {
		for /* final */ type_parameter in cls.getTypeParameters() {
			for /* final */ bound in type_parameter.getBounds() {
				if bound.getTypeName().contains(&cls.getName()) {
					return true;
				}
			}
		}
		return false;
	}

	/// Tests if the given value can be assigned to the target type following the Java generics rules.
	/// @param value the value to be checked.
	/// @param type  the target type.
	/// @return {@code true} if {@code value} is an instance of {@code type}.
	pub fn is_instance(value: &java::lang::Object, r#type: &java::lang::reflect::Type) -> bool {
		if r#type == null {
			return false;
		}
		return if value == null { !(java::lang::instance_of::<Class>(r#type)) || !(r#type as Class).isPrimitive() } else { crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(&value.getClass(), r#type, null)? };
	}

	/// Maps type variables.
	/// @param <T>               the generic type of the class in question.
	/// @param cls               the class in question.
	/// @param parameterizedType the parameterized type.
	/// @param typeVarAssigns    the map to be filled.
	fn map_type_variables_to_arguments<T>(cls: &java::lang::Class, parameterized_type: &java::lang::reflect::ParameterizedType, type_var_assigns: &java::util::Map) /* thrown(java.lang.IllegalStateException) */ {
		// capture the type variables from the owner type that have assignments
		/* final */ let owner_type: Type = parameterized_type.getOwnerType();
		if java::lang::instance_of::<ParameterizedType>(owner_type) {
			// recursion to make sure the owner's owner type gets processed
			crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::map_type_variables_to_arguments(cls, owner_type as ParameterizedType, type_var_assigns)?;
		}
		// parameterizedType is a generic interface/class (or it's in the owner
		// hierarchy of said interface/class) implemented/extended by the class
		// cls. Find out which type variables of cls are type arguments of
		// parameterizedType:
		/* final */ let type_args: [Type; _] = parameterized_type.getActualTypeArguments();
		// of the cls's type variables that are arguments of parameterizedType,
		// find out which ones can be determined from the super type's arguments
		/* final */ let type_vars: [TypeVariable; _] = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_raw_type(parameterized_type)?.getTypeParameters();
		// use List view of type parameters of cls so the contains() method can be used:
		/* final */ let type_var_list: List = Arrays::asList(&cls.getTypeParameters());
		for i in 0..type_args.length {
			/* final */ let type_var: TypeVariable = type_vars[i];
			/* final */ let type_arg: Type = type_args[i];
			// argument of parameterizedType is a type variable of cls
			if type_var_list.contains(type_arg) && // the super type.
			type_var_assigns.containsKey(type_var) {
				// map the assignment to the cls's type variable
				type_var_assigns.put(type_arg as TypeVariable, &type_var_assigns.get(type_var));
			}
		}
	}

	/// Strips out the redundant upper bound types in type variable types and wildcard types (or it would with wildcard types if multiple upper bounds were
	/// allowed).
	/// <p>
	/// Example, with the variable type declaration:
	/// </p>
	/// <pre>{@code
	/// <K extends java.util.Collection<String> & java.util.List<String>>
	/// }</pre>
	/// <p>
	/// since {@link List} is a subinterface of {@link Collection}, this method will return the bounds as if the declaration had been:
	/// </p>
	/// <pre>{@code
	/// <K extends java.util.List<String>>
	/// }</pre>
	/// @param bounds an array of types representing the upper bounds of either {@link WildcardType} or {@link TypeVariable}, not {@code null}.
	/// @return an array containing the values from {@code bounds} minus the redundant types.
	/// @throws NullPointerException if {@code bounds} is {@code null}.
	pub fn normalize_upper_bounds(bounds: &[java::lang::reflect::Type]) -> &[java::lang::reflect::Type] {
		Objects::requireNonNull(bounds, "bounds");
		// don't bother if there's only one (or none) type
		if bounds.length < 2 {
			return bounds;
		}
		/* final */ let types: Set = HashSet::new(bounds.length);
		for /* final */ type1 in bounds {
			let mut subtype_found: bool = false;
			for /* final */ type2 in bounds {
				if type1 != type2 && crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(type2, type1, null)? {
					subtype_found = true;
					break;
				}
			}
			if !subtype_found {
				types.add(type1);
			}
		}
		return types.toArray(crate::org::apache::commons::lang3::array_utils::EMPTY_TYPE_ARRAY);
	}

	/// Delegates to {@link #normalizeUpperBounds(Type[])} unless {@code bounds} is empty in which case return an array with the element {@code Object.class}.
	/// @param bounds bounds an array of types representing the upper bounds of either {@link WildcardType} or {@link TypeVariable}, not {@code null}.
	/// @return result from {@link #normalizeUpperBounds(Type[])} unless {@code bounds} is empty in which case return an array with the element
	/// {@code Object.class}.
	fn normalize_upper_to_object(bounds: &[java::lang::reflect::Type]) -> &[java::lang::reflect::Type] {
		return if bounds.length == 0 { &[java::lang::class_of::<Object>()] } else { crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::normalize_upper_bounds(bounds)? };
	}

	/// Creates a parameterized type instance.
	/// @param rawClass        the raw class to create a parameterized type instance for.
	/// @param typeVariableMap the map used for parameterization.
	/// @return {@link ParameterizedType}.
	/// @throws NullPointerException if either {@code rawClass} or {@code typeVariableMap} is {@code null}.
	/// @since 3.2
	pub fn parameterize(raw_class: &java::lang::Class, type_variable_map: &java::util::Map) -> java::lang::reflect::ParameterizedType {
		Objects::requireNonNull(raw_class, "rawClass");
		Objects::requireNonNull(type_variable_map, "typeVariableMap");
		return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::parameterize_with_owner(null, raw_class, &crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::extract_type_arguments_from(type_variable_map, &raw_class.getTypeParameters())?);
	}

	/// Creates a parameterized type instance.
	/// @param rawClass      the raw class to create a parameterized type instance for.
	/// @param typeArguments the types used for parameterization.
	/// @return {@link ParameterizedType}.
	/// @throws NullPointerException if {@code rawClass} is {@code null}.
	/// @since 3.2
	pub fn parameterize(raw_class: &java::lang::Class, type_arguments: &[java::lang::reflect::Type]) -> java::lang::reflect::ParameterizedType {
		return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::parameterize_with_owner(null, raw_class, type_arguments);
	}

	/// Formats a {@link ParameterizedType} as a {@link String}.
	/// @param parameterizedType {@link ParameterizedType} to format.
	/// @return String.
	fn parameterized_type_to_string(parameterized_type: &java::lang::reflect::ParameterizedType) -> java::lang::String {
		/* final */ let builder: StringBuilder = StringBuilder::new();
		/* final */ let use_owner: Type = parameterized_type.getOwnerType();
		/* final */ let raw: Class = parameterized_type.getRawType() as Class;
		if use_owner == null {
			builder.append(&raw.getName());
		} else {
			if java::lang::instance_of::<Class>(use_owner) {
				builder.append(&(use_owner as Class).getName());
			} else {
				builder.append(use_owner);
			}
			builder.append('.').append(&raw.getSimpleName());
		}
		/* final */ let recursive_type_indexes: [i32; _] = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::find_recursive_types(parameterized_type);
		if recursive_type_indexes.length > 0 {
			crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::append_recursive_types(builder, recursive_type_indexes, &parameterized_type.getActualTypeArguments())?;
		} else {
			crate::org::apache::commons::lang3::reflect::type_utils::GT_JOINER.join(builder, parameterized_type.getActualTypeArguments() as [Object; _])?;
		}
		return builder.toString();
	}

	/// Creates a parameterized type instance.
	/// @param owner           the owning type.
	/// @param rawClass        the raw class to create a parameterized type instance for.
	/// @param typeVariableMap the map used for parameterization.
	/// @return {@link ParameterizedType}.
	/// @throws NullPointerException if either {@code rawClass} or {@code typeVariableMap} is {@code null}.
	/// @since 3.2
	pub fn parameterize_with_owner(owner: &java::lang::reflect::Type, raw_class: &java::lang::Class, type_variable_map: &java::util::Map) -> java::lang::reflect::ParameterizedType {
		Objects::requireNonNull(raw_class, "rawClass");
		Objects::requireNonNull(type_variable_map, "typeVariableMap");
		return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::parameterize_with_owner(owner, raw_class, &crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::extract_type_arguments_from(type_variable_map, &raw_class.getTypeParameters())?);
	}

	/// Creates a parameterized type instance.
	/// @param owner         the owning type.
	/// @param rawClass      the raw class to create a parameterized type instance for.
	/// @param typeArguments the types used for parameterization.
	/// @return {@link ParameterizedType}.
	/// @throws NullPointerException if {@code rawClass} is {@code null}.
	/// @since 3.2
	pub fn parameterize_with_owner(owner: &java::lang::reflect::Type, raw_class: &java::lang::Class, type_arguments: &[java::lang::reflect::Type]) -> java::lang::reflect::ParameterizedType {
		Objects::requireNonNull(raw_class, "rawClass");
		/* final */ let mut use_owner: Type;
		if raw_class.getEnclosingClass() == null {
			Validate::is_true(owner == null, "no owner allowed for top-level %s", raw_class)?;
			use_owner = null;
		} else if owner == null {
			use_owner = raw_class.getEnclosingClass();
		} else {
			Validate::is_true(&crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(owner, &raw_class.getEnclosingClass())?, "%s is invalid owner type for parameterized %s", owner, raw_class)?;
			use_owner = owner;
		}
		Validate::no_null_elements(type_arguments, "null type argument at index %s")?;
		Validate::is_true(raw_class.getTypeParameters().length == type_arguments.length, "invalid number of type parameters specified: expected %d, got %d", raw_class.getTypeParameters().length, type_arguments.length)?;
		return ParameterizedTypeImpl::new(raw_class, use_owner, type_arguments);
	}

	/// Finds the mapping for {@code type} in {@code typeVarAssigns}.
	/// @param type           the type to be replaced.
	/// @param typeVarAssigns the map with type variables.
	/// @return the replaced type.
	/// @throws IllegalArgumentException if the type cannot be substituted.
	fn substitute_type_variables(r#type: &java::lang::reflect::Type, type_var_assigns: &java::util::Map) -> java::lang::reflect::Type {
		if java::lang::instance_of::<TypeVariable>(r#type) && type_var_assigns != null {
			/* final */ let replacement_type: Type = type_var_assigns.get(r#type);
			if replacement_type == null {
				return Err(IllegalArgumentException::new("missing assignment type for type variable " + r#type));
			}
			return replacement_type;
		}
		return r#type;
	}

	/// Formats a {@link TypeVariable} including its {@link GenericDeclaration}.
	/// @param typeVariable the type variable to create a String representation for, not {@code null}.
	/// @return String.
	/// @throws NullPointerException if {@code typeVariable} is {@code null}.
	/// @since 3.2
	pub fn to_long_string(type_variable: &java::lang::reflect::TypeVariable) -> java::lang::String {
		Objects::requireNonNull(type_variable, "typeVariable");
		/* final */ let buf: StringBuilder = StringBuilder::new();
		/* final */ let d: GenericDeclaration = type_variable.getGenericDeclaration();
		if java::lang::instance_of::<Class>(d) {
			let mut c: Class = d as Class;
			while true {
				if c.getEnclosingClass() == null {
					buf.insert(0, &c.getName());
					break;
				}
				buf.insert(0, &c.getSimpleName()).insert(0, '.');
				c = c.getEnclosingClass();
			}
		} else if java::lang::instance_of::<Type>(d) {
			// not possible as of now
			buf.append(&crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::to_string(d as Type)?);
		} else {
			buf.append(d);
		}
		return buf.append(':').append(&crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::type_variable_to_string(type_variable)).toString();
	}

	/// Formats a given type as a Java-esque String.
	/// @param type the type to create a String representation for, not {@code null}.
	/// @return String.
	/// @throws NullPointerException if {@code type} is {@code null}.
	/// @since 3.2
	pub fn to_string(r#type: &java::lang::reflect::Type) -> java::lang::String {
		Objects::requireNonNull(r#type, "type");
		if java::lang::instance_of::<Class>(r#type) {
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::class_to_string(r#type as Class)?;
		}
		if java::lang::instance_of::<ParameterizedType>(r#type) {
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::parameterized_type_to_string(r#type as ParameterizedType)?;
		}
		if java::lang::instance_of::<WildcardType>(r#type) {
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::wildcard_type_to_string(r#type as WildcardType);
		}
		if java::lang::instance_of::<TypeVariable>(r#type) {
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::type_variable_to_string(r#type as TypeVariable);
		}
		if java::lang::instance_of::<GenericArrayType>(r#type) {
			return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::generic_array_type_to_string(r#type as GenericArrayType)?;
		}
		return Err(IllegalArgumentException::new(&ObjectUtils::identity_to_string(r#type)));
	}

	/// Determines whether or not specified types satisfy the bounds of their mapped type variables. When a type parameter extends another (such as
	/// {@code <T, S extends T>}), uses another as a type parameter (such as {@code <T, S extends Comparable>>}), or otherwise depends on another type variable
	/// to be specified, the dependencies must be included in {@code typeVarAssigns}.
	/// @param typeVariableMap specifies the potential types to be assigned to the type variables, not {@code null}.
	/// @return whether or not the types can be assigned to their respective type variables.
	/// @throws NullPointerException if {@code typeVariableMap} is {@code null}.
	pub fn types_satisfy_variables(type_variable_map: &java::util::Map) -> bool {
		Objects::requireNonNull(type_variable_map, "typeVariableMap");
		// type variable.
		for /* final */ entry in type_variable_map.entrySet() {
			/* final */ let type_var: TypeVariable = entry.getKey();
			/* final */ let r#type: Type = entry.getValue();
			for /* final */ bound in crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_implicit_bounds(type_var) {
				if !crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::is_assignable(r#type, &crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::substitute_type_variables(bound, type_variable_map)?, type_variable_map)? {
					return false;
				}
			}
		}
		return true;
	}

	/// Formats a {@link TypeVariable} as a {@link String}.
	/// @param typeVariable {@link TypeVariable} to format.
	/// @return String.
	fn type_variable_to_string(type_variable: &java::lang::reflect::TypeVariable) -> java::lang::String {
		/* final */ let builder: StringBuilder = StringBuilder::new(&type_variable.getName());
		/* final */ let bounds: [Type; _] = type_variable.getBounds();
		if bounds.length > 0 && !(bounds.length == 1 && java::lang::class_of::<Object>().equals(bounds[0])) {
			// https://issues.apache.org/jira/projects/LANG/issues/LANG-1698
			// There must be a better way to avoid a stack overflow on Java 17 and up.
			// Bounds are different in Java 17 and up where instead of Object you can get an interface like Comparable.
			/* final */ let bound: Type = bounds[0];
			let mut append: bool = true;
			if java::lang::instance_of::<ParameterizedType>(bound) {
				/* final */ let raw_type: Type = (bound as ParameterizedType).getRawType();
				if java::lang::instance_of::<Class>(raw_type) && (raw_type as Class).isInterface() {
					// Avoid recursion and stack overflow on Java 17 and up.
					append = false;
				}
			}
			if append {
				builder.append(" extends ");
				crate::org::apache::commons::lang3::reflect::type_utils::AMP_JOINER.join(builder, bounds)?;
			}
		}
		return builder.toString();
	}

	/// Unrolls variables in a type bounds array.
	/// @param typeArguments assignments {@link Map}.
	/// @param bounds        in which to expand variables.
	/// @return {@code bounds} with any variables reassigned.
	fn unroll_bounds(type_arguments: &java::util::Map, bounds: &[java::lang::reflect::Type]) -> &[java::lang::reflect::Type] {
		let mut result: [Type; _] = bounds;
		let mut i: i32 = 0;
		{
			while i < result.length {
				/* final */ let unrolled: Type = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::unroll_variables(type_arguments, result[i]);
				if unrolled == null {
					result = ArrayUtils::remove(result, { let i_ = i; i -= 1; i_ })?;
				} else {
					result[i] = unrolled;
				}
				i += 1;
			}
		}
		return result;
	}

	/// Looks up {@code typeVariable} in {@code typeVarAssigns} <em>transitively</em>, i.e. keep looking until the value found is <em>not</em> a type variable.
	/// @param typeVariable   the type variable to look up.
	/// @param typeVarAssigns the map used for the look-up.
	/// @return Type or {@code null} if some variable was not in the map.
	fn unroll_variable_assignments(type_variable: &mut java::lang::reflect::TypeVariable, type_var_assigns: &java::util::Map) -> java::lang::reflect::Type {
		let mut result: Type;
		loop {
			result = type_var_assigns.get(type_variable);
			if !(java::lang::instance_of::<TypeVariable>(result)) || result.equals(type_variable) {
				break;
			}
			type_variable = result as TypeVariable;
			if !(true) {
				break;
			}
		}
		return result;
	}

	/// Gets a type representing {@code type} with variable assignments "unrolled."
	/// @param typeArguments as from {@link TypeUtils#getTypeArguments(Type, Class)}.
	/// @param type          the type to unroll variable assignments for.
	/// @return Type.
	/// @since 3.2
	pub fn unroll_variables(type_arguments: &mut java::util::Map, r#type: &java::lang::reflect::Type) -> java::lang::reflect::Type {
		if type_arguments == null {
			type_arguments = Collections::emptyMap();
		}
		if crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::contains_type_variables(r#type) {
			if java::lang::instance_of::<TypeVariable>(r#type) {
				return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::unroll_variables(type_arguments, &type_arguments.get(r#type))?;
			}
			if java::lang::instance_of::<ParameterizedType>(r#type) {
				/* final */ let p: ParameterizedType = r#type as ParameterizedType;
				/* final */ let mut parameterized_type_arguments: Map;
				if p.getOwnerType() == null {
					parameterized_type_arguments = type_arguments;
				} else {
					parameterized_type_arguments = HashMap::new(type_arguments);
					parameterized_type_arguments.putAll(&crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::get_type_arguments(p)?);
				}
				/* final */ let args: [Type; _] = p.getActualTypeArguments();
				for i in 0..args.length {
					/* final */ let unrolled: Type = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::unroll_variables(parameterized_type_arguments, args[i])?;
					if unrolled != null {
						args[i] = unrolled;
					}
				}
				return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::parameterize_with_owner(&p.getOwnerType(), p.getRawType() as Class, args)?;
			}
			if java::lang::instance_of::<WildcardType>(r#type) {
				/* final */ let wild: WildcardType = r#type as WildcardType;
				return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::wildcard_type().with_upper_bounds(&crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::unroll_bounds(type_arguments, &wild.getUpperBounds())?).with_lower_bounds(&crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::unroll_bounds(type_arguments, &wild.getLowerBounds())?).build();
			}
		}
		return r#type;
	}

	/// Creates a new {@link WildcardTypeBuilder}.
	/// @return a new {@link WildcardTypeBuilder}.
	/// @since 3.2
	pub fn wildcard_type() -> crate::org::apache::commons::lang3::reflect::type_utils::WildcardTypeBuilder {
		return WildcardTypeBuilder::new();
	}

	/// Formats a {@link WildcardType} as a {@link String}.
	/// @param wildcardType {@link WildcardType} to format.
	/// @return String.
	fn wildcard_type_to_string(wildcard_type: &java::lang::reflect::WildcardType) -> java::lang::String {
		/* final */ let builder: StringBuilder = StringBuilder::new().append('?');
		/* final */ let lower_bounds: [Type; _] = wildcard_type.getLowerBounds();
		/* final */ let upper_bounds: [Type; _] = wildcard_type.getUpperBounds();
		if lower_bounds.length > 1 || lower_bounds.length == 1 && lower_bounds[0] != null {
			crate::org::apache::commons::lang3::reflect::type_utils::AMP_JOINER.join(&builder.append(" super "), lower_bounds)?;
		} else if upper_bounds.length > 1 || upper_bounds.length == 1 && !java::lang::class_of::<Object>().equals(upper_bounds[0]) {
			crate::org::apache::commons::lang3::reflect::type_utils::AMP_JOINER.join(&builder.append(" extends "), upper_bounds)?;
		}
		return builder.toString();
	}

	/// Wraps the specified {@link Class} in a {@link Typed} wrapper.
	/// @param <T>  generic type.
	/// @param type to wrap.
	/// @return {@code Typed<T>}.
	/// @since 3.2
	pub fn wrap<T>(r#type: &java::lang::Class) -> crate::org::apache::commons::lang3::reflect::typed::Typed {
		return crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::wrap(r#type as Type);
	}

	/// Wraps the specified {@link Type} in a {@link Typed} wrapper.
	/// @param <T>  inferred generic type.
	/// @param type to wrap.
	/// @return {@code Typed<T>}.
	/// @since 3.2
	pub fn wrap<T>(r#type: &java::lang::reflect::Type) -> crate::org::apache::commons::lang3::reflect::typed::Typed {
		return || r#type;
	}

	pub fn new() -> crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils {
		let mut self_ = TypeUtils;
	// empty
		self_
	}
}

static AMP_JOINER: crate::org::apache::commons::lang3::appendable_joiner::AppendableJoiner = AppendableJoiner<Type>::builder().set_delimiter(" & ").set_element_appender(|a, e| a.append(&to_string(e)?)).get();

static CTJ_JOINER: crate::org::apache::commons::lang3::appendable_joiner::AppendableJoiner = AppendableJoiner<TypeVariable>::builder().set_delimiter(", ").set_element_appender(|a, e| a.append(&crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::any_to_string(e))).get();

static GT_JOINER: crate::org::apache::commons::lang3::appendable_joiner::AppendableJoiner = AppendableJoiner::builder().set_prefix("<").set_suffix(">").set_delimiter(", ").set_element_appender(|a, e| a.append(&crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::any_to_string(e))).get();

pub static WILDCARD_ALL: java::lang::reflect::WildcardType = crate::org::apache::commons::lang3::reflect::type_utils::TypeUtils::wildcard_type().with_upper_bounds(java::lang::class_of::<Object>()).build();

/// GenericArrayType implementation class.
struct GenericArrayTypeImpl {
	component_type: java::lang::reflect::Type,
}

impl GenericArrayTypeImpl {
	fn new(component_type: &java::lang::reflect::Type) -> crate::org::apache::commons::lang3::reflect::type_utils::GenericArrayTypeImpl {
		let mut self_ = GenericArrayTypeImpl {
			component_type: null,
		};

		self_.componentType = component_type;
		self_
	}

	/// {@inheritDoc}
	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		return obj == self || java::lang::instance_of::<GenericArrayType>(obj) && TypeUtils::equals(self, obj as GenericArrayType);
	}

	/// {@inheritDoc}
	pub fn get_generic_component_type(&self) -> java::lang::reflect::Type {
		return self.component_type;
	}

	/// {@inheritDoc}
	pub fn hash_code(&self) -> i32 {
		let mut result: i32 = 67 << 4;
		result |= self.component_type.hashCode();
		return result;
	}

	/// {@inheritDoc}
	pub fn to_string(&self) -> java::lang::String {
		return TypeUtils::to_string(self)?;
	}
}

impl java::lang::reflect::GenericArrayType for GenericArrayTypeImpl {}

impl java::lang::reflect::Type for GenericArrayTypeImpl {}

/// ParameterizedType implementation class.
struct ParameterizedTypeImpl {
	raw: java::lang::Class,
	use_owner: java::lang::reflect::Type,
	type_arguments: &[java::lang::reflect::Type],
}

impl ParameterizedTypeImpl {
	fn new(raw_class: &java::lang::Class, use_owner: &java::lang::reflect::Type, type_arguments: &[java::lang::reflect::Type]) -> crate::org::apache::commons::lang3::reflect::type_utils::ParameterizedTypeImpl {
		let mut self_ = ParameterizedTypeImpl {
			raw: null,
			use_owner: null,
			type_arguments: null,
		};

		self_.raw = raw_class;
		self_.useOwner = use_owner;
		self_.typeArguments = Arrays::copyOf(type_arguments, type_arguments.length, java::lang::class_of::<[Type; _]>());
		self_
	}

	/// {@inheritDoc}
	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		return obj == self || java::lang::instance_of::<ParameterizedType>(obj) && TypeUtils::equals(self, obj as ParameterizedType);
	}

	/// {@inheritDoc}
	pub fn get_actual_type_arguments(&self) -> &[java::lang::reflect::Type] {
		return self.type_arguments.clone();
	}

	/// {@inheritDoc}
	pub fn get_owner_type(&self) -> java::lang::reflect::Type {
		return self.use_owner;
	}

	/// {@inheritDoc}
	pub fn get_raw_type(&self) -> java::lang::reflect::Type {
		return self.raw;
	}

	/// {@inheritDoc}
	pub fn hash_code(&self) -> i32 {
		let mut result: i32 = 71 << 4;
		result |= self.raw.hashCode();
		result <<= 4;
		result |= Objects::hashCode(self.use_owner);
		result <<= 8;
		result |= Arrays::hashCode(self.type_arguments);
		return result;
	}

	/// {@inheritDoc}
	pub fn to_string(&self) -> java::lang::String {
		return TypeUtils::to_string(self)?;
	}
}

impl java::lang::reflect::ParameterizedType for ParameterizedTypeImpl {}

impl java::lang::reflect::Type for ParameterizedTypeImpl {}

/// {@link WildcardType} builder.
/// @since 3.2
pub struct WildcardTypeBuilder {
	upper_bounds: &[java::lang::reflect::Type],
	lower_bounds: &[java::lang::reflect::Type],
}

impl WildcardTypeBuilder {
	fn new() -> crate::org::apache::commons::lang3::reflect::type_utils::WildcardTypeBuilder {
		let mut self_ = WildcardTypeBuilder {
			upper_bounds: null,
			lower_bounds: null,
		};
		self_
	}

	/// {@inheritDoc}
	pub fn build(&self) -> java::lang::reflect::WildcardType {
		return WildcardTypeImpl::new(self.upper_bounds, self.lower_bounds);
	}

	/// Specify lower bounds of the wildcard type to build.
	/// @param bounds to set
	/// @return {@code this} instance.
	pub fn with_lower_bounds(&mut self, bounds: &[java::lang::reflect::Type]) -> crate::org::apache::commons::lang3::reflect::type_utils::WildcardTypeBuilder {
		self.lowerBounds = bounds;
		return self;
	}

	/// Specify upper bounds of the wildcard type to build.
	/// @param bounds to set.
	/// @return {@code this} instance.
	pub fn with_upper_bounds(&mut self, bounds: &[java::lang::reflect::Type]) -> crate::org::apache::commons::lang3::reflect::type_utils::WildcardTypeBuilder {
		self.upperBounds = bounds;
		return self;
	}
}

impl crate::org::apache::commons::lang3::builder::builder::Builder for WildcardTypeBuilder {}

/// WildcardType implementation class.
struct WildcardTypeImpl {
	upper_bounds: &[java::lang::reflect::Type],
	lower_bounds: &[java::lang::reflect::Type],
}

impl WildcardTypeImpl {
	fn new(upper_bounds: &[java::lang::reflect::Type], lower_bounds: &[java::lang::reflect::Type]) -> crate::org::apache::commons::lang3::reflect::type_utils::WildcardTypeImpl {
		let mut self_ = WildcardTypeImpl {
			upper_bounds: null,
			lower_bounds: null,
		};

		self_.upperBounds = ObjectUtils::get_if_null(upper_bounds, crate::org::apache::commons::lang3::array_utils::EMPTY_TYPE_ARRAY);
		self_.lowerBounds = ObjectUtils::get_if_null(lower_bounds, crate::org::apache::commons::lang3::array_utils::EMPTY_TYPE_ARRAY);
		self_
	}

	/// {@inheritDoc}
	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		return obj == self || java::lang::instance_of::<WildcardType>(obj) && TypeUtils::equals(self, obj as WildcardType);
	}

	/// {@inheritDoc}
	pub fn get_lower_bounds(&self) -> &[java::lang::reflect::Type] {
		return self.lower_bounds.clone();
	}

	/// {@inheritDoc}
	pub fn get_upper_bounds(&self) -> &[java::lang::reflect::Type] {
		return self.upper_bounds.clone();
	}

	/// {@inheritDoc}
	pub fn hash_code(&self) -> i32 {
		let mut result: i32 = 73 << 8;
		result |= Arrays::hashCode(self.upper_bounds);
		result <<= 8;
		result |= Arrays::hashCode(self.lower_bounds);
		return result;
	}

	/// {@inheritDoc}
	pub fn to_string(&self) -> java::lang::String {
		return TypeUtils::to_string(self)?;
	}
}

impl java::lang::reflect::WildcardType for WildcardTypeImpl {}

impl java::lang::reflect::Type for WildcardTypeImpl {}