use java::lang::reflect::AccessibleObject;
use java::lang::reflect::Constructor;
use java::lang::reflect::Member;
use java::lang::reflect::Method;
use java::lang::reflect::Modifier;
use crate::org::apache::commons::lang3::class_utils::ClassUtils;

/// Contains common code for working with {@link java.lang.reflect.Method Methods}/{@link java.lang.reflect.Constructor Constructors},
/// extracted and refactored from {@link MethodUtils} when it was imported from Commons BeanUtils.
struct MemberUtils;

impl MemberUtils {
	const ACCESS_TEST: i32 = Modifier::PUBLIC | Modifier::PROTECTED | Modifier::PRIVATE;

	// TODO extract an interface to implement compareParameterSets(...)?
	/// Compares the relative fitness of two Constructors in terms of how well they match a set of runtime parameter types, such that a list ordered by the
	/// results of the comparison would return the best match first (least).
	/// @param left   the "left" Constructor.
	/// @param right  the "right" Constructor.
	/// @param actual the runtime parameter types to match against. {@code left}/{@code right}.
	/// @return int consistent with {@code compare} semantics.
	fn compare_constructor_fit(left: &java::lang::reflect::Constructor, right: &java::lang::reflect::Constructor, actual: &[java::lang::Class]) -> i32 {
		return crate::org::apache::commons::lang3::reflect::member_utils::MemberUtils::compare_parameter_types(&Executable::of(left), &Executable::of(right), actual);
	}

	/// Compares the relative fitness of two Methods in terms of how well they match a set of runtime parameter types, such that a list ordered by the results of
	/// the comparison would return the best match first (least).
	/// @param left   the "left" Method.
	/// @param right  the "right" Method.
	/// @param actual the runtime parameter types to match against. {@code left}/{@code right}.
	/// @return int consistent with {@code compare} semantics.
	fn compare_method_fit(left: &java::lang::reflect::Method, right: &java::lang::reflect::Method, actual: &[java::lang::Class]) -> i32 {
		return crate::org::apache::commons::lang3::reflect::member_utils::MemberUtils::compare_parameter_types(&Executable::of(left), &Executable::of(right), actual);
	}

	/// Compares the relative fitness of two Executables in terms of how well they match a set of runtime parameter types, such that a list ordered by the
	/// results of the comparison would return the best match first (least).
	/// @param left   the "left" Executable.
	/// @param right  the "right" Executable.
	/// @param actual the runtime parameter types to match against. {@code left}/{@code right}.
	/// @return int consistent with {@code compare} semantics.
	fn compare_parameter_types(left: &crate::org::apache::commons::lang3::reflect::member_utils::Executable, right: &crate::org::apache::commons::lang3::reflect::member_utils::Executable, actual: &[java::lang::Class]) -> i32 {
		/* final */ let left_cost: f32 = crate::org::apache::commons::lang3::reflect::member_utils::MemberUtils::get_total_transformation_cost(actual, left);
		/* final */ let right_cost: f32 = crate::org::apache::commons::lang3::reflect::member_utils::MemberUtils::get_total_transformation_cost(actual, right);
		return Float::compare(left_cost, right_cost);
	}

	/// Gets the number of steps needed to turn the source class into the destination class. This represents the number of steps in the object hierarchy graph.
	/// @param srcClass  The source class.
	/// @param destClass The destination class.
	/// @return The cost of transforming an object.
	fn get_object_transformation_cost(src_class: &mut java::lang::Class, dest_class: &java::lang::Class) -> f32 {
		if dest_class.isPrimitive() {
			return crate::org::apache::commons::lang3::reflect::member_utils::MemberUtils::get_primitive_promotion_cost(src_class, dest_class);
		}
		let mut cost: f32 = 0.0f;
		while src_class != null && !dest_class.equals(src_class) {
			if dest_class.isInterface() && ClassUtils::is_assignable(src_class, dest_class) {
				// slight penalty for interface match.
				// we still want an exact match to override an interface match,
				// but
				// an interface match should override anything where we have to
				// get a superclass.
				cost += 0.25f;
				break;
			}
			cost += 1;
			src_class = src_class.getSuperclass();
		}
		/* 
	         * If the destination class is null, we've traveled all the way up to an Object match. We'll penalize this by adding 1.5 to the cost.
	         */ 
		if src_class == null {
			cost += 1.5f;
		}
		return cost;
	}

	/// Gets the number of steps required to promote a primitive to another type.
	/// @param srcClass  the (primitive) source class.
	/// @param destClass the (primitive) destination class.
	/// @return The cost of promoting the primitive.
	fn get_primitive_promotion_cost(src_class: &java::lang::Class, dest_class: &java::lang::Class) -> f32 {
		if src_class == null {
			return 1.5f;
		}
		let mut cost: f32 = 0.0f;
		let mut cls: Class = src_class;
		if !cls.isPrimitive() {
			// slight unwrapping penalty
			cost += 0.1f;
			cls = ClassUtils::wrapper_to_primitive(cls);
		}
		// Increase the cost as the loop widens the type.
		{
			let mut i: i32 = 0;
			while cls != dest_class && i < crate::org::apache::commons::lang3::reflect::member_utils::WIDENING_PRIMITIVE_TYPES.length {
				if cls == crate::org::apache::commons::lang3::reflect::member_utils::WIDENING_PRIMITIVE_TYPES[i] {
					cost += 0.1f;
					if i < crate::org::apache::commons::lang3::reflect::member_utils::WIDENING_PRIMITIVE_TYPES.length - 1 {
						cls = crate::org::apache::commons::lang3::reflect::member_utils::WIDENING_PRIMITIVE_TYPES[i + 1];
					}
				}
				i += 1;
			}
		}
		return cost;
	}

	/// Gets the sum of the object transformation cost for each class in the source argument list.
	/// @param srcArgs    The source arguments.
	/// @param executable The executable to calculate transformation costs for.
	/// @return The total transformation cost.
	fn get_total_transformation_cost(src_args: &[java::lang::Class], executable: &crate::org::apache::commons::lang3::reflect::member_utils::Executable) -> f32 {
		/* final */ let dest_args: [Class; _] = executable.get_parameter_types();
		/* final */ let is_var_args: bool = executable.is_var_args();
		// "source" and "destination" are the actual and declared args respectively.
		let mut total_cost: f32 = 0.0f;
		/* final */ let normal_args_len: i64 = if is_var_args { dest_args.length - 1 } else { dest_args.length };
		if src_args.length < normal_args_len {
			return Float::MAX_VALUE;
		}
		for i in 0..normal_args_len {
			total_cost += crate::org::apache::commons::lang3::reflect::member_utils::MemberUtils::get_object_transformation_cost(src_args[i], dest_args[i]);
		}
		if is_var_args {
			// When isVarArgs is true, srcArgs and dstArgs may differ in length.
			// There are two special cases to consider:
			/* final */ let no_var_args_passed: bool = src_args.length < dest_args.length;
			/* final */ let explicit_array_for_varargs: bool = src_args.length == dest_args.length && src_args[src_args.length - 1] != null && src_args[src_args.length - 1].isArray();
			/* final */ let var_args_cost: f32 = 0.001f;
			/* final */ let dest_class: Class = dest_args[dest_args.length - 1].getComponentType();
			if no_var_args_passed {
				// When no varargs passed, the best match is the most generic matching type, not the most specific.
				total_cost += crate::org::apache::commons::lang3::reflect::member_utils::MemberUtils::get_object_transformation_cost(dest_class, java::lang::class_of::<Object>()) + var_args_cost;
			} else if explicit_array_for_varargs {
				/* final */ let source_class: Class = src_args[src_args.length - 1].getComponentType();
				total_cost += crate::org::apache::commons::lang3::reflect::member_utils::MemberUtils::get_object_transformation_cost(source_class, dest_class) + var_args_cost;
			} else {
				// This is typical varargs case.
				for i in dest_args.length - 1..src_args.length {
					/* final */ let src_class: Class = src_args[i];
					total_cost += crate::org::apache::commons::lang3::reflect::member_utils::MemberUtils::get_object_transformation_cost(src_class, dest_class) + var_args_cost;
				}
			}
		}
		return total_cost;
	}

	/// Tests whether a {@link Member} is accessible.
	/// @param member Member to test, may be null.
	/// @return {@code true} if {@code m} is accessible.
	fn is_accessible(member: &java::lang::reflect::Member) -> bool {
		return crate::org::apache::commons::lang3::reflect::member_utils::MemberUtils::is_public(member) && !member.isSynthetic();
	}

	fn is_matching_constructor(method: &java::lang::reflect::Constructor, parameter_types: &[java::lang::Class]) -> bool {
		return crate::org::apache::commons::lang3::reflect::member_utils::MemberUtils::is_matching_executable(&Executable::of(method), parameter_types);
	}

	fn is_matching_executable(method: &crate::org::apache::commons::lang3::reflect::member_utils::Executable, parameter_types: &[java::lang::Class]) -> bool {
		/* final */ let method_parameter_types: [Class; _] = method.get_parameter_types();
		if ClassUtils::is_assignable(parameter_types, method_parameter_types, true) {
			return true;
		}
		if method.is_var_args() {
			let mut i: i32;
			{
				i = 0;
				while i < method_parameter_types.length - 1 && i < parameter_types.length {
					if !ClassUtils::is_assignable(parameter_types[i], method_parameter_types[i], true) {
						return false;
					}
					i += 1;
				}
			}
			/* final */ let var_arg_parameter_type: Class = method_parameter_types[method_parameter_types.length - 1].getComponentType();
			{
				while i < parameter_types.length {
					if !ClassUtils::is_assignable(parameter_types[i], var_arg_parameter_type, true) {
						return false;
					}
					i += 1;
				}
			}
			return true;
		}
		return false;
	}

	fn is_matching_method(method: &java::lang::reflect::Method, parameter_types: &[java::lang::Class]) -> bool {
		return crate::org::apache::commons::lang3::reflect::member_utils::MemberUtils::is_matching_executable(&Executable::of(method), parameter_types);
	}

	/// Tests whether a given set of modifiers implies package access.
	/// @param modifiers to test.
	/// @return {@code true} unless {@code package}/{@code protected}/{@code private} modifier detected
	fn is_package(modifiers: i32) -> bool {
		return (modifiers & crate::org::apache::commons::lang3::reflect::member_utils::MemberUtils::ACCESS_TEST) == 0;
	}

	/// Tests whether a {@link Member} is public.
	/// @param member Member to test, may be null.
	/// @return {@code true} if {@code m} is public.
	fn is_public(member: &java::lang::reflect::Member) -> bool {
		return member != null && Modifier::isPublic(&member.getModifiers());
	}

	/// Tests whether a {@link Member} is static.
	/// @param member Member to test, may be null.
	/// @return {@code true} if {@code m} is static.
	fn is_static(member: &java::lang::reflect::Member) -> bool {
		return member != null && Modifier::isStatic(&member.getModifiers());
	}

	/// Default access superclass workaround.
	/// <p>
	/// When a {@code public} class has a default access superclass with {@code public} members,
	/// these members are accessible. Calling them from compiled code works fine.
	/// Unfortunately, on some JVMs, using reflection to invoke these members
	/// seems to (wrongly) prevent access even when the modifier is {@code public}.
	/// Calling {@code setAccessible(true)} solves the problem but will only work from
	/// sufficiently privileged code. Better workarounds would be gratefully
	/// accepted.
	/// </p>
	/// @param obj the AccessibleObject to set as accessible, may be null.
	/// @return a boolean indicating whether the accessibility of the object was set to true.
	fn set_accessible_workaround<T: java::lang::reflect::AccessibleObject>(obj: T) -> T {
		if AccessibleObjects::is_accessible(obj) {
			return obj;
		}
		/* final */ let m: Member = obj as Member;
		if crate::org::apache::commons::lang3::reflect::member_utils::MemberUtils::is_public(m) && crate::org::apache::commons::lang3::reflect::member_utils::MemberUtils::is_package(&m.getDeclaringClass().getModifiers()) {
			let r0 = 'try0: {
				obj.setAccessible(true);
				return obj;
				break 'try0 Ok(());
			};
			match r0 {
				Err(ignored) if java::lang::instance_of::<SecurityException>(ignored) => {// Ignore in favor of subsequent IllegalAccessException
				},
				Err(_) => (),
				Ok(_) => {
					return obj;
				}
			}
		}
		return obj;
	}
}

static WIDENING_PRIMITIVE_TYPES: &[java::lang::Class] = &[// byte
Byte::TYPE, // short
Short::TYPE, // char
Character::TYPE, // int
Integer::TYPE, // long
Long::TYPE, // float
Float::TYPE, // double
Double::TYPE];

/// A class providing a subset of the API of java.lang.reflect.Executable in Java 1.8,
/// providing a common representation for function signatures for Constructors and Methods.
struct Executable {
	parameter_types: &[java::lang::Class],
	is_var_args: bool,
}

impl Executable {
	fn of(constructor: &java::lang::reflect::Constructor) -> crate::org::apache::commons::lang3::reflect::member_utils::Executable {
		return Executable::new(constructor);
	}

	fn of(method: &java::lang::reflect::Method) -> crate::org::apache::commons::lang3::reflect::member_utils::Executable {
		return Executable::new(method);
	}

	fn new(constructor: &java::lang::reflect::Constructor) -> crate::org::apache::commons::lang3::reflect::member_utils::Executable {
		let mut self_ = Executable {
			parameter_types: null,
			is_var_args: false,
		};

		self_.parameter_types = constructor.getParameterTypes();
		self_.is_var_args = constructor.isVarArgs();
		self_
	}

	fn new(method: &java::lang::reflect::Method) -> crate::org::apache::commons::lang3::reflect::member_utils::Executable {
		let mut self_ = Executable {
			parameter_types: null,
			is_var_args: false,
		};

		self_.parameter_types = method.getParameterTypes();
		self_.is_var_args = method.isVarArgs();
		self_
	}

	pub fn get_parameter_types(&self) -> &[java::lang::Class] {
		return self.parameter_types;
	}

	pub fn is_var_args(&self) -> bool {
		return self.is_var_args;
	}
}