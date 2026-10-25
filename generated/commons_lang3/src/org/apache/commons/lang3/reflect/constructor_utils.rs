use java::lang::reflect::Constructor;
use java::lang::reflect::InvocationTargetException;
use java::util::Objects;
use crate::org::apache::commons::lang3::ArrayUtils;
use crate::org::apache::commons::lang3::ClassUtils;

/// Utility reflection methods focused on constructors, modeled after {@link MethodUtils}.
/// <h2>Known Limitations</h2>
/// <h3>Accessing Public Constructors In A Default Access Superclass</h3>
/// <p>
/// There is an issue when invoking {@code public} constructors contained in a default access superclass. Reflection correctly locates these constructors and
/// assigns them as {@code public}. However, an {@link IllegalAccessException} is thrown if the constructor is invoked.
/// </p>
/// <p>
/// {@link ConstructorUtils} contains a workaround for this situation: it will attempt to call {@link java.lang.reflect.AccessibleObject#setAccessible(boolean)}
/// on this constructor. If this call succeeds, then the method can be invoked as normal. This call will only succeed when the application has sufficient
/// security privileges. If this call fails then a warning will be logged and the method may fail.
/// </p>
/// @since 2.5
pub struct ConstructorUtils;

impl ConstructorUtils {
	/// Finds a constructor given a class and signature, checking accessibility.
	/// <p>
	/// This finds the constructor and ensures that it is accessible. The constructor signature must match the parameter types exactly.
	/// </p>
	/// @param <T>            the constructor type.
	/// @param cls            the class to find a constructor for, not {@code null}.
	/// @param parameterTypes the array of parameter types, {@code null} treated as empty.
	/// @return the constructor, {@code null} if no matching accessible constructor found.
	/// @throws NullPointerException if {@code cls} is {@code null}
	/// @throws SecurityException    Thrown if a security manager is present and the caller's class loader is not the same as or an ancestor of the class loader
	/// for the class and invocation of {@link SecurityManager#checkPackageAccess(String)} denies access to the package of the
	/// class.
	/// @see Class#getConstructor
	/// @see #getAccessibleConstructor(java.lang.reflect.Constructor)
	pub fn get_accessible_constructor<T>(cls: &/* Java */ java::lang::Class /**/, parameter_types: &[/* Java */ java::lang::Class /**/]) -> /* Java */ java::lang::reflect::Constructor /**/ {
		Objects::requireNonNull(cls, "cls");
		let r0 = 'try0: {
			return org::apache::commons::lang3::reflect::constructor_utils::ConstructorUtils::get_accessible_constructor(&cls.getConstructor(parameter_types));
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ NoSuchMethodException) => {
				unimplemented!();
			},
			Err(_) => {
				unimplemented!();
			},
			Ok(_) => {
				return org::apache::commons::lang3::reflect::constructor_utils::ConstructorUtils::get_accessible_constructor(&cls.getConstructor(parameter_types));
			}
		}
	}

	/// Checks if the specified constructor is accessible.
	/// <p>
	/// This simply ensures that the constructor is accessible.
	/// </p>
	/// @param <T>  the constructor type.
	/// @param ctor the prototype constructor object, not {@code null}.
	/// @return the constructor, {@code null} if no matching accessible constructor found.
	/// @see SecurityManager
	/// @throws NullPointerException if {@code ctor} is {@code null}
	/// @throws SecurityException    Thrown if a security manager is present and a caller's class loader is not the same as or an ancestor of the class loader
	/// for a class and invocation of {@link SecurityManager#checkPackageAccess(String)} denies access to the package of the class.
	pub fn get_accessible_constructor<T>(ctor: &/* Java */ java::lang::reflect::Constructor /**/) -> /* Java */ java::lang::reflect::Constructor /**/ {
		Objects::requireNonNull(ctor, "ctor");
		return if MemberUtils::is_accessible(ctor) && org::apache::commons::lang3::reflect::constructor_utils::ConstructorUtils::is_accessible(&ctor.getDeclaringClass()) { ctor } else { null };
	}

	/// Finds an accessible constructor with compatible parameters.
	/// <p>
	/// This checks all the constructor and finds one with compatible parameters This requires that every parameter is assignable from the given parameter types.
	/// This is a more flexible search than the normal exact matching algorithm.
	/// </p>
	/// <p>
	/// First it checks if there is a constructor matching the exact signature. If not then all the constructors of the class are checked to see if their
	/// signatures are assignment-compatible with the parameter types. The first assignment-compatible matching constructor is returned.
	/// </p>
	/// @param <T>            the constructor type.
	/// @param cls            the class to find a constructor for, not {@code null}.
	/// @param parameterTypes find method with compatible parameters.
	/// @return the constructor, null if no matching accessible constructor found.
	/// @throws NullPointerException Thrown if {@code cls} is {@code null}
	/// @throws SecurityException    Thrown if a security manager is present and the caller's class loader is not the same as or an ancestor of the class loader for the
	/// class and invocation of {@link SecurityManager#checkPackageAccess(String)} denies access to the package of the class.
	/// @see SecurityManager#checkPackageAccess(String)
	pub fn get_matching_accessible_constructor<T>(cls: &/* Java */ java::lang::Class /**/, parameter_types: &[/* Java */ java::lang::Class /**/]) -> /* Java */ java::lang::reflect::Constructor /**/ {
		Objects::requireNonNull(cls, "cls");
		// most of the time this works and it's much faster
		let r0 = 'try0: {
			return MemberUtils::set_accessible_workaround(&cls.getConstructor(parameter_types));
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ NoSuchMethodException) => {// ignore
			},
			Err(_) => (),
			Ok(_) => {
				return MemberUtils::set_accessible_workaround(&cls.getConstructor(parameter_types));
			}
		}
		let mut result: Constructor<T> = null;
		/* 
	         * (1) Class.getConstructors() is documented to return Constructor<T> so as long as the array is not subsequently modified, everything's fine.
	         */ 
		/* final */ let ctors: [Constructor<?>; _] = cls.getConstructors();
		// return best match:
		for ctor in ctors {
			// compare parameters
			if MemberUtils::is_matching_constructor(ctor, parameter_types) {
				// get accessible version of constructor
				ctor = org::apache::commons::lang3::reflect::constructor_utils::ConstructorUtils::get_accessible_constructor(ctor);
				if ctor != null {
					MemberUtils::set_accessible_workaround(ctor);
					if result == null || MemberUtils::compare_constructor_fit(ctor, result, parameter_types) < 0 {
						// temporary variable for annotation, see comment above (1)
						/* final */ let constructor: Constructor<T> = ctor as Constructor<T>;
						result = constructor;
					}
				}
			}
		}
		return result;
	}

	/// Returns a new instance of the specified class inferring the right constructor from the types of the arguments.
	/// <p>
	/// This locates and calls a constructor. The constructor signature must match the argument types by assignment compatibility.
	/// </p>
	/// @param <T>  the type to be constructed.
	/// @param cls  the class to be constructed, not {@code null}.
	/// @param args the array of arguments, {@code null} treated as empty.
	/// @return new instance of {@code cls}, not {@code null}.
	/// @throws NullPointerException        Thrown if {@code cls} is {@code null}.
	/// @throws NoSuchMethodException       Thrown if a matching constructor cannot be found.
	/// @throws IllegalAccessException      Thrown if the found {@code Constructor} is enforcing Java language access control and the underlying constructor is
	/// inaccessible.
	/// @throws IllegalArgumentException    Thrown if:
	/// <ul>
	/// <li>the number of actual and formal parameters differ; or</li>
	/// <li>an unwrapping conversion for primitive arguments fails; or</li>
	/// <li>after possible unwrapping, a parameter value cannot be converted to the corresponding formal parameter type by a
	/// method invocation conversion; if this constructor pertains to an enum type.
	/// </ul>
	/// @throws InstantiationException      Thrown if the class that declares the underlying constructor represents an abstract class.
	/// @throws InvocationTargetException   Thrown if the underlying constructor throws an exception.
	/// @throws ExceptionInInitializerError Thrown if the initialization provoked by this method fails.
	/// @throws SecurityException           Thrown if a security manager is present and the caller's class loader is not the same as or an ancestor of the class
	/// loader for the class and invocation of {@link SecurityManager#checkPackageAccess(String)} denies access to the
	/// package of the class.
	/// @see #invokeConstructor(Class, Object[], Class[])
	pub fn invoke_constructor<T>(cls: &/* Java */ java::lang::Class /**/, args: &[()]) -> T {
		/* final */ let actuals: [(); _] = ArrayUtils::null_to_empty(args);
		return org::apache::commons::lang3::reflect::constructor_utils::ConstructorUtils::invoke_constructor(cls, actuals, &ClassUtils::to_class(actuals))?;
	}

	/// Returns a new instance of the specified class choosing the right constructor from the list of parameter types.
	/// <p>
	/// This locates and calls a constructor. The constructor signature must match the parameter types by assignment compatibility.
	/// </p>
	/// @param <T>            the type to be constructed.
	/// @param cls            the class to be constructed, not {@code null}.
	/// @param args           the array of arguments, {@code null} treated as empty.
	/// @param parameterTypes the array of parameter types, {@code null} treated as empty.
	/// @return new instance of {@code cls}, not {@code null}
	/// @throws NullPointerException        Thrown if {@code cls} is {@code null}.
	/// @throws NoSuchMethodException       Thrown if a matching constructor cannot be found.
	/// @throws IllegalAccessException      Thrown if the found {@code Constructor} is enforcing Java language access control and the underlying constructor is
	/// inaccessible.
	/// @throws IllegalArgumentException    Thrown if:
	/// <ul>
	/// <li>the number of actual and formal parameters differ; or</li>
	/// <li>an unwrapping conversion for primitive arguments fails; or</li>
	/// <li>after possible unwrapping, a parameter value cannot be converted to the corresponding formal parameter type by a
	/// method invocation conversion; if this constructor pertains to an enum type.
	/// </ul>
	/// @throws InstantiationException      Thrown if the class that declares the underlying constructor represents an abstract class.
	/// @throws InvocationTargetException   Thrown if the underlying constructor throws an exception.
	/// @throws ExceptionInInitializerError Thrown if the initialization provoked by this method fails.
	/// @throws SecurityException           Thrown if a security manager is present and the caller's class loader is not the same as or an ancestor of the class
	/// loader for the class and invocation of {@link SecurityManager#checkPackageAccess(String)} denies access to the
	/// package of the class.
	/// @see Constructor#newInstance(Object...)
	/// @see Constructor#newInstance
	pub fn invoke_constructor<T>(cls: &/* Java */ java::lang::Class /**/, args: &[()], parameter_types: &[/* Java */ java::lang::Class /**/]) -> T {
		/* final */ let actuals: [(); _] = ArrayUtils::null_to_empty(args);
		/* final */ let ctor: Constructor<T> = org::apache::commons::lang3::reflect::constructor_utils::ConstructorUtils::get_matching_accessible_constructor(cls, &ArrayUtils::null_to_empty(parameter_types));
		if ctor == null {
			return Err(NoSuchMethodException::new(format!("No such accessible constructor on object: {a0 = cls.getName()}")));
		}
		return ctor.newInstance(&MethodUtils::to_var_args(ctor, actuals));
	}

	/// Returns a new instance of the specified class inferring the right constructor from the types of the arguments.
	/// <p>
	/// This locates and calls a constructor. The constructor signature must match the argument types exactly.
	/// </p>
	/// @param <T>  the type to be constructed.
	/// @param cls  the class to be constructed, not {@code null}.
	/// @param args the array of arguments, {@code null} treated as empty.
	/// @return new instance of {@code cls}, not {@code null}.
	/// @throws NullPointerException        Thrown if {@code cls} is {@code null}.
	/// @throws NoSuchMethodException       Thrown if a matching constructor cannot be found.
	/// @throws IllegalAccessException      Thrown if the found {@code Constructor} is enforcing Java language access control and the underlying constructor is
	/// inaccessible.
	/// @throws IllegalArgumentException    Thrown if:
	/// <ul>
	/// <li>the number of actual and formal parameters differ; or</li>
	/// <li>an unwrapping conversion for primitive arguments fails; or</li>
	/// <li>after possible unwrapping, a parameter value cannot be converted to the corresponding formal parameter type by a
	/// method invocation conversion; if this constructor pertains to an enum type.
	/// </ul>
	/// @throws InstantiationException      Thrown if the class that declares the underlying constructor represents an abstract class.
	/// @throws InvocationTargetException   Thrown if the underlying constructor throws an exception.
	/// @throws ExceptionInInitializerError Thrown if the initialization provoked by this method fails.
	/// @throws SecurityException           Thrown if a security manager is present and the caller's class loader is not the same as or an ancestor of the class
	/// loader for the class and invocation of {@link SecurityManager#checkPackageAccess(String)} denies access to the
	/// package of the class.
	/// @see Constructor#newInstance(Object...)
	/// @see #invokeExactConstructor(Class, Object[], Class[])
	pub fn invoke_exact_constructor<T>(cls: &/* Java */ java::lang::Class /**/, args: &[()]) -> T {
		/* final */ let actuals: [(); _] = ArrayUtils::null_to_empty(args);
		return org::apache::commons::lang3::reflect::constructor_utils::ConstructorUtils::invoke_exact_constructor(cls, actuals, &ClassUtils::to_class(actuals))?;
	}

	/// Returns a new instance of the specified class choosing the right constructor from the list of parameter types.
	/// <p>
	/// This locates and calls a constructor. The constructor signature must match the parameter types exactly.
	/// </p>
	/// @param <T>            the type to construct.
	/// @param cls            the class to construct, not {@code null}.
	/// @param args           the array of arguments, {@code null} treated as empty.
	/// @param parameterTypes the array of parameter types, {@code null} treated as empty.
	/// @return new instance of {@code cls}, not {@code null}.
	/// @throws NullPointerException        Thrown if {@code cls} is {@code null}.
	/// @throws NoSuchMethodException       Thrown if a matching constructor cannot be found.
	/// @throws IllegalAccessException      Thrown if the found {@code Constructor} is enforcing Java language access control and the underlying constructor is
	/// inaccessible.
	/// @throws IllegalArgumentException    Thrown if:
	/// <ul>
	/// <li>the number of actual and formal parameters differ; or</li>
	/// <li>an unwrapping conversion for primitive arguments fails; or</li>
	/// <li>after possible unwrapping, a parameter value cannot be converted to the corresponding formal parameter type by a
	/// method invocation conversion; if this constructor pertains to an enum type.
	/// </ul>
	/// @throws InstantiationException      Thrown if the class that declares the underlying constructor represents an abstract class.
	/// @throws InvocationTargetException   Thrown if the underlying constructor throws an exception.
	/// @throws ExceptionInInitializerError Thrown if the initialization provoked by this method fails.
	/// @throws SecurityException           Thrown if a security manager is present and the caller's class loader is not the same as or an ancestor of the class
	/// loader for the class and invocation of {@link SecurityManager#checkPackageAccess(String)} denies access to the
	/// package of the class.
	/// @see Constructor#newInstance(Object...)
	pub fn invoke_exact_constructor<T>(cls: &/* Java */ java::lang::Class /**/, args: &[()], parameter_types: &[/* Java */ java::lang::Class /**/]) -> T {
		/* final */ let ctor: Constructor<T> = org::apache::commons::lang3::reflect::constructor_utils::ConstructorUtils::get_accessible_constructor(cls, &ArrayUtils::null_to_empty(parameter_types));
		if ctor == null {
			return Err(NoSuchMethodException::new(format!("No such accessible constructor on object: {a0 = cls.getName()}")));
		}
		return ctor.newInstance(&ArrayUtils::null_to_empty(args));
	}

	/// Tests whether the specified class is generally accessible, i.e. is declared in an entirely {@code public} manner.
	/// @param type to check.
	/// @return {@code true} if {@code type} and any enclosing classes are {@code public}.
	/// @throws SecurityException Thrown if a security manager is present and a caller's class loader is not the same as or an ancestor of the class loader for a
	/// class and invocation of {@link SecurityManager#checkPackageAccess(String)} denies access to the package of the class.
	fn is_accessible(type_: &/* Java */ java::lang::Class /**/) -> bool {
		let mut cls: Class<?> = type_;
		while cls != null {
			if !ClassUtils::is_public(cls) {
				return false;
			}
			cls = cls.getEnclosingClass();
		}
		return true;
	}

	pub fn new() -> org::apache::commons::lang3::reflect::constructor_utils::ConstructorUtils {// empty
	}
}