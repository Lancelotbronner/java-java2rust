use java::lang::annotation::Annotation;
use java::lang::reflect::Array;
use java::lang::reflect::Executable;
use java::lang::reflect::InvocationTargetException;
use java::lang::reflect::Method;
use java::lang::reflect::Type;
use java::lang::reflect::TypeVariable;
use java::util::ArrayList;
use java::util::Arrays;
use java::util::Collections;
use java::util::Comparator;
use java::util::Iterator;
use java::util::LinkedHashSet;
use java::util::List;
use java::util::Map;
use java::util::Objects;
use java::util::Set;
use java::util::TreeMap;
use java::util::stream::Collectors;
use java::util::stream::Stream;
use crate::org::apache::commons::lang3::array_utils::ArrayUtils;
use crate::org::apache::commons::lang3::class_utils::ClassUtils;
use crate::org::apache::commons::lang3::class_utils::Interfaces;
use crate::org::apache::commons::lang3::validate::Validate;
use crate::org::apache::commons::lang3::stream::lang_collectors::LangCollectors;
use crate::org::apache::commons::lang3::stream::streams::Streams;

/// Utility reflection methods focused on {@link Method}s, originally from Commons BeanUtils.
/// Differences from the BeanUtils version may be noted, especially where similar functionality
/// already existed within Lang.
/// <h2>Known Limitations</h2>
/// <h3>Accessing Public Methods In A Default Access Superclass</h3>
/// <p>There is an issue when invoking {@code public} methods contained in a default access superclass on JREs prior to 1.4.
/// Reflection locates these methods fine and correctly assigns them as {@code public}.
/// However, an {@link IllegalAccessException} is thrown if the method is invoked.</p>
/// <p>
/// {@link MethodUtils} contains a workaround for this situation.
/// It will attempt to call {@link java.lang.reflect.AccessibleObject#setAccessible(boolean)} on this method.
/// If this call succeeds, then the method can be invoked as normal.
/// This call will only succeed when the application has sufficient security privileges.
/// If this call fails then the method may fail.
/// </p>
/// @since 2.5
pub struct MethodUtils;

impl MethodUtils {
	/// Computes the aggregate number of inheritance hops between assignable argument class types.  Returns -1
	/// if the arguments aren't assignable.  Fills a specific purpose for getMatchingMethod and is not generalized.
	/// @param fromClassArray the Class array to calculate the distance from.
	/// @param toClassArray the Class array to calculate the distance to.
	/// @return the aggregate number of inheritance hops between assignable argument class types.
	fn distance(from_class_array: &[java::lang::Class], to_class_array: &[java::lang::Class]) -> i32 {
		let mut answer: i32 = 0;
		if !ClassUtils::is_assignable(from_class_array, to_class_array, true) {
			return -1;
		}
		for offset in 0..from_class_array.length {
			// Note InheritanceUtils.distance() uses different scoring system.
			/* final */ let a_class: Class = from_class_array[offset];
			/* final */ let to_class: Class = to_class_array[offset];
			if a_class == null || a_class.equals(to_class) {
				continue;
			}
			if ClassUtils::is_assignable(a_class, to_class, true) && !ClassUtils::is_assignable(a_class, to_class, false) {
				answer += 1;
			} else {
				answer += 2;
			}
		}
		return answer;
	}

	/// Gets an accessible method (that is, one that can be invoked via reflection) that implements the specified Method. If no such method can be found, return
	/// {@code null}.
	/// @param cls The implementing class, may be null.
	/// @param method The method that we wish to call, may be null.
	/// @return The accessible method or null.
	/// @since 3.19.0
	pub fn get_accessible_method(cls: &java::lang::Class, method: &java::lang::reflect::Method) -> java::lang::reflect::Method {
		if !MemberUtils::is_public(method) {
			unimplemented!();
		}
		// If the declaring class is public, we are done
		if ClassUtils::is_public(cls) {
			return method;
		}
		/* final */ let method_name: String = method.getName();
		/* final */ let parameter_types: [Class; _] = method.getParameterTypes();
		// Check the implemented interfaces and subinterfaces
		/* final */ let method2: Method = crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_accessible_method_from_interface_nest(cls, method_name, parameter_types);
		// Check the superclass chain
		return if method2 != null { method2 } else { crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_accessible_method_from_superclass(cls, method_name, parameter_types) };
	}

	/// Gets an accessible method (that is, one that can be invoked via reflection) with given name and parameters. If no such method can be found, return
	/// {@code null}. This is just a convenience wrapper for {@link #getAccessibleMethod(Method)}.
	/// @param cls            get method from this class.
	/// @param methodName     get method with this name.
	/// @param parameterTypes with these parameters types.
	/// @return The accessible method.
	pub fn get_accessible_method(cls: &java::lang::Class, method_name: &java::lang::String, parameter_types: &[java::lang::Class]) -> java::lang::reflect::Method {
		return crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_accessible_method(&crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_method_object(cls, method_name, parameter_types));
	}

	/// Gets an accessible method (that is, one that can be invoked via reflection) that implements the specified Method. If no such method can be found, return
	/// {@code null}.
	/// @param method The method that we wish to call, may be null.
	/// @return The accessible method
	pub fn get_accessible_method(method: &java::lang::reflect::Method) -> java::lang::reflect::Method {
		return if method != null { crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_accessible_method(&method.getDeclaringClass(), method) } else { null };
	}

	/// Gets an accessible method (that is, one that can be invoked via
	/// reflection) that implements the specified method, by scanning through
	/// all implemented interfaces and subinterfaces. If no such method
	/// can be found, return {@code null}.
	/// <p>
	/// There isn't any good reason why this method must be {@code private}.
	/// It is because there doesn't seem any reason why other classes should
	/// call this rather than the higher level methods.
	/// </p>
	/// @param cls Parent class for the interfaces to be checked.
	/// @param methodName Method name of the method we wish to call.
	/// @param parameterTypes The parameter type signatures.
	/// @return the accessible method or {@code null} if not found.
	fn get_accessible_method_from_interface_nest(cls: &mut java::lang::Class, method_name: &java::lang::String, parameter_types: &[java::lang::Class]) -> java::lang::reflect::Method {
		// Search up the superclass chain
		{
			while cls != null {
				// Check the implemented interfaces of the parent class
				/* final */ let interfaces: [Class; _] = cls.getInterfaces();
				for /* final */ an_interface in interfaces {
					// Is this interface public?
					if !ClassUtils::is_public(an_interface) {
						continue;
					}
					// Does the method exist on this interface?
					let r0 = 'try0: {
						return an_interface.getDeclaredMethod(method_name, parameter_types);
						break 'try0 Ok(());
					};
					match r0 {
						Err(ignored) if java::lang::instance_of::<NoSuchMethodException>(ignored) => {/* 
	                     * Swallow, if no method is found after the loop then this method returns null.
	                     */ 
						},
						Err(_) => (),
						Ok(_) => {
							return an_interface.getDeclaredMethod(method_name, parameter_types);
						}
					}
					// Recursively check our parent interfaces
					/* final */ let method: Method = crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_accessible_method_from_interface_nest(an_interface, method_name, parameter_types);
					if method != null {
						return method;
					}
				}
				cls = cls.getSuperclass();
			}
		}
		unimplemented!();
	}

	/// Gets an accessible method (that is, one that can be invoked via
	/// reflection) by scanning through the superclasses. If no such method
	/// can be found, return {@code null}.
	/// @param cls Class to be checked.
	/// @param methodName Method name of the method we wish to call.
	/// @param parameterTypes The parameter type signatures.
	/// @return the accessible method or {@code null} if not found.
	fn get_accessible_method_from_superclass(cls: &java::lang::Class, method_name: &java::lang::String, parameter_types: &[java::lang::Class]) -> java::lang::reflect::Method {
		let mut parent_class: Class = cls.getSuperclass();
		while parent_class != null {
			if ClassUtils::is_public(parent_class) {
				return crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_method_object(parent_class, method_name, parameter_types);
			}
			parent_class = parent_class.getSuperclass();
		}
		unimplemented!();
	}

	/// Gets a combination of {@link ClassUtils#getAllSuperclasses(Class)} and {@link ClassUtils#getAllInterfaces(Class)}, one from superclasses, one from
	/// interfaces, and so on in a breadth first way.
	/// @param cls the class to look up, may be {@code null}.
	/// @return the combined {@link List} of superclasses and interfaces in order going up from this one {@code null} if null input.
	fn get_all_superclasses_and_interfaces(cls: &java::lang::Class) -> java::util::List {
		if cls == null {
			unimplemented!();
		}
		/* final */ let all_super_classes_and_interfaces: List = ArrayList::new();
		/* final */ let all_superclasses: List = ClassUtils::get_all_superclasses(cls);
		let mut super_class_index: i32 = 0;
		/* final */ let all_interfaces: List = ClassUtils::get_all_interfaces(cls);
		let mut interface_index: i32 = 0;
		while interface_index < all_interfaces.size() || super_class_index < all_superclasses.size() {
			/* final */ let mut acls: Class;
			if interface_index >= all_interfaces.size() || super_class_index < all_superclasses.size() && super_class_index < interface_index {
				acls = all_superclasses.get({ let super_class_index_ = super_class_index; super_class_index += 1; super_class_index_ });
			} else {
				acls = all_interfaces.get({ let interface_index_ = interface_index; interface_index += 1; interface_index_ });
			}
			all_super_classes_and_interfaces.add(acls);
		}
		return all_super_classes_and_interfaces;
	}

	/// Gets the annotation object with the given annotation type that is present on the given method or optionally on any equivalent method in super classes and
	/// interfaces. Returns null if the annotation type was not present.
	/// <p>
	/// Stops searching for an annotation once the first annotation of the specified type has been found. Additional annotations of the specified type will be
	/// silently ignored.
	/// </p>
	/// @param <A>           the annotation type.
	/// @param method        the {@link Method} to query, may be null.
	/// @param annotationCls the {@link Annotation} to check if is present on the method.
	/// @param searchSupers  determines if a lookup in the entire inheritance hierarchy of the given class is performed if the annotation was not directly
	/// present.
	/// @param ignoreAccess  determines if underlying method has to be accessible.
	/// @return the first matching annotation, or {@code null} if not found.
	/// @throws NullPointerException if either the method or annotation class is {@code null}.
	/// @throws SecurityException    if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	/// @since 3.6
	pub fn get_annotation<A: java::lang::annotation::Annotation>(method: &java::lang::reflect::Method, annotation_cls: &java::lang::Class, search_supers: bool, ignore_access: bool) -> A {
		Objects::requireNonNull(method, "method");
		Objects::requireNonNull(annotation_cls, "annotationCls");
		if !ignore_access && !MemberUtils::is_accessible(method) {
			unimplemented!();
		}
		let mut annotation: A = method.getAnnotation(annotation_cls);
		if annotation == null && search_supers {
			/* final */ let mcls: Class = method.getDeclaringClass();
			/* final */ let classes: List = crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_all_superclasses_and_interfaces(mcls);
			for /* final */ acls in classes {
				/* final */ let equivalent_method: Method = if ignore_access { crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_matching_method(acls, &method.getName(), &method.getParameterTypes())? } else { crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_matching_accessible_method(acls, &method.getName(), &method.getParameterTypes()) };
				if equivalent_method != null {
					annotation = equivalent_method.getAnnotation(annotation_cls);
					if annotation != null {
						break;
					}
				}
			}
		}
		return annotation;
	}

	fn get_invoke_method(force_access: bool, method_name: &java::lang::String, parameter_types: &[java::lang::Class], cls: &java::lang::Class) -> java::lang::reflect::Method {
		/* final */ let mut method: Method;
		if force_access {
			method = crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_matching_method(cls, method_name, parameter_types)?;
			AccessibleObjects::set_accessible(method);
		} else {
			method = crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_matching_accessible_method(cls, method_name, parameter_types);
		}
		return method;
	}

	/// Gets an accessible method that matches the given name and has compatible parameters. Compatible parameters mean that every method parameter is assignable
	/// from the given parameters. In other words, it finds a method with the given name that will take the parameters given.
	/// <p>
	/// This method is used by {@link #invokeMethod(Object object, String methodName, Object[] args, Class[] parameterTypes)}.
	/// </p>
	/// <p>
	/// This method can match primitive parameter by passing in wrapper classes. For example, a {@link Boolean} will match a primitive {@code boolean} parameter.
	/// </p>
	/// @param cls            find method in this class.
	/// @param methodName     find method with this name.
	/// @param requestTypes find method with most compatible parameters.
	/// @return The accessible method or null.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn get_matching_accessible_method(cls: &java::lang::Class, method_name: &java::lang::String, request_types: &[java::lang::Class]) -> java::lang::reflect::Method {
		/* final */ let candidate: Method = crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_method_object(cls, method_name, request_types);
		if candidate != null {
			return MemberUtils::set_accessible_workaround(candidate);
		}
		// search through all methods
		/* final */ let methods: [Method; _] = cls.getMethods();
		/* final */ let matching_methods: List = Stream::of(methods).filter(|method| method.getName().equals(method_name) && MemberUtils::is_matching_method(method, request_types)).collect(&Collectors::toList());
		// Sort methods by signature to force deterministic result
		matching_methods.sort(crate::org::apache::commons::lang3::reflect::method_utils::METHOD_BY_SIGNATURE);
		let mut best_match: Method = null;
		for /* final */ method in matching_methods {
			// get accessible version of method
			/* final */ let accessible_method: Method = crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_accessible_method(method);
			if accessible_method != null && (best_match == null || MemberUtils::compare_method_fit(accessible_method, best_match, request_types) < 0) {
				best_match = accessible_method;
			}
		}
		if best_match != null {
			MemberUtils::set_accessible_workaround(best_match);
			if best_match.isVarArgs() {
				/* final */ let best_match_parameter_types: [Class; _] = best_match.getParameterTypes();
				/* final */ let var_arg_type: Class = best_match_parameter_types[best_match_parameter_types.length - 1].getComponentType();
				for paramIdx in best_match_parameter_types.length - 1..request_types.length {
					/* final */ let parameter_type: Class = request_types[param_idx];
					if !ClassUtils::is_assignable(parameter_type, var_arg_type, true) {
						unimplemented!();
					}
				}
			}
		}
		return best_match;
	}

	/// Gets a method whether or not it's accessible. If no such method can be found, return {@code null}.
	/// @param cls            The class that will be subjected to the method search.
	/// @param methodName     The method that we wish to call.
	/// @param parameterTypes Argument class types.
	/// @throws IllegalStateException if there is no unique result.
	/// @throws NullPointerException  if the class is {@code null}.
	/// @return The method.
	/// @since 3.5
	pub fn get_matching_method(cls: &java::lang::Class, method_name: &java::lang::String, parameter_types: &[java::lang::Class]) -> java::lang::reflect::Method {
		Objects::requireNonNull(cls, "cls");
		Validate::not_empty(method_name, "methodName")?;
		/* final */ let methods: List = Stream::of(&cls.getDeclaredMethods()).filter(|method| method.getName().equals(method_name)).collect(&Collectors::toList());
		/* final */ let all_superclasses_and_interfaces: List = crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_all_superclasses_and_interfaces(cls);
		Collections::reverse(all_superclasses_and_interfaces);
		all_superclasses_and_interfaces.stream().map(Class::getDeclaredMethods).flatMap(Stream::of).filter(|method| method.get_name().equals(method_name)).for_each(methods::add);
		for /* final */ method in methods {
			if Arrays::deepEquals(&method.getParameterTypes(), parameter_types) {
				return method;
			}
		}
		/* final */ let candidates: TreeMap = TreeMap::new();
		methods.stream().filter(|method| ClassUtils::is_assignable(parameter_types, &method.getParameterTypes(), true)).forEach(|method| {
			/* final */ let distance: i32 = crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::distance(parameter_types, &method.getParameterTypes());
			/* final */ let candidates_at_distance: List = candidates.computeIfAbsent(distance, |k| ArrayList::new());
			candidates_at_distance.add(method);
		});
		if candidates.isEmpty() {
			unimplemented!();
		}
		/* final */ let best_candidates: List = candidates.values().iterator().next();
		if best_candidates.size() == 1 || !Objects::equals(&best_candidates.get(0).getDeclaringClass(), &best_candidates.get(1).getDeclaringClass()) {
			return best_candidates.get(0);
		}
		return Err(IllegalStateException::new(&String::format("Found multiple candidates for method %s on class %s : %s", method_name + Stream::of(parameter_types).map(String::valueOf).collect(&Collectors::joining(",", "(", ")")), &cls.getName(), &best_candidates.stream().map(Method::toString).collect(&Collectors::joining(",", "[", "]")))));
	}

	/// Gets a Method, or {@code null} if a checked {@link Class#getMethod(String, Class...) } exception is thrown.
	/// @param cls            Receiver for {@link Class#getMethod(String, Class...)}.
	/// @param name           the name of the method.
	/// @param parameterTypes the list of parameters.
	/// @return a Method or {@code null}.
	/// @see SecurityManager#checkPermission
	/// @see Class#getMethod(String, Class...)
	/// @since 3.15.0
	pub fn get_method_object(cls: &java::lang::Class, name: &java::lang::String, parameter_types: &[java::lang::Class]) -> java::lang::reflect::Method {
		let r0 = 'try0: {
			return if name != null && cls != null { cls.getMethod(name, parameter_types) } else { null };
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<NoSuchMethodException>(e) || java::lang::instance_of::<SecurityException>(e) => {
				unimplemented!();
			},
			Err(_) => {
				unimplemented!();
			},
			Ok(_) => {
				return if name != null && cls != null { cls.getMethod(name, parameter_types) } else { null };
			}
		}
	}

	/// Gets all class level public methods of the given class that are annotated with the given annotation.
	/// @param cls           the {@link Class} to query.
	/// @param annotationCls the {@link Annotation} that must be present on a method to be matched.
	/// @return a list of Methods (possibly empty).
	/// @throws NullPointerException if the class or annotation are {@code null}.
	/// @since 3.4
	pub fn get_methods_list_with_annotation(cls: &java::lang::Class, annotation_cls: &java::lang::Class) -> java::util::List {
		return crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_methods_list_with_annotation(cls, annotation_cls, false, false);
	}

	/// Gets all methods of the given class that are annotated with the given annotation.
	/// @param cls           the {@link Class} to query.
	/// @param annotationCls the {@link Annotation} that must be present on a method to be matched.
	/// @param searchSupers  determines if a lookup in the entire inheritance hierarchy of the given class should be performed.
	/// @param ignoreAccess  determines if non-public methods should be considered.
	/// @return a list of Methods (possibly empty).
	/// @throws NullPointerException if either the class or annotation class is {@code null}.
	/// @since 3.6
	pub fn get_methods_list_with_annotation(cls: &java::lang::Class, annotation_cls: &java::lang::Class, search_supers: bool, ignore_access: bool) -> java::util::List {
		Objects::requireNonNull(cls, "cls");
		Objects::requireNonNull(annotation_cls, "annotationCls");
		/* final */ let classes: List = if search_supers { crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_all_superclasses_and_interfaces(cls) } else { ArrayList::new() };
		classes.add(0, cls);
		/* final */ let annotated_methods: List = ArrayList::new();
		classes.forEach(|acls| {
			/* final */ let methods: [Method; _] = if ignore_access { acls.getDeclaredMethods() } else { acls.getMethods() };
			Stream::of(methods).filter(|method| method.isAnnotationPresent(annotation_cls)).forEachOrdered(annotatedMethods::add);
		});
		return annotated_methods;
	}

	/// Gets all class level public methods of the given class that are annotated with the given annotation.
	/// @param cls           the {@link Class} to query.
	/// @param annotationCls the {@link java.lang.annotation.Annotation} that must be present on a method to be matched.
	/// @return an array of Methods (possibly empty).
	/// @throws NullPointerException if the class or annotation are {@code null}
	/// @since 3.4
	pub fn get_methods_with_annotation(cls: &java::lang::Class, annotation_cls: &java::lang::Class) -> &[java::lang::reflect::Method] {
		return crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_methods_with_annotation(cls, annotation_cls, false, false);
	}

	/// Gets all methods of the given class that are annotated with the given annotation.
	/// @param cls           the {@link Class} to query.
	/// @param annotationCls the {@link java.lang.annotation.Annotation} that must be present on a method to be matched.
	/// @param searchSupers  determines if a lookup in the entire inheritance hierarchy of the given class should be performed.
	/// @param ignoreAccess  determines if non-public methods should be considered.
	/// @return an array of Methods (possibly empty).
	/// @throws NullPointerException if the class or annotation are {@code null}.
	/// @since 3.6
	pub fn get_methods_with_annotation(cls: &java::lang::Class, annotation_cls: &java::lang::Class, search_supers: bool, ignore_access: bool) -> &[java::lang::reflect::Method] {
		return crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_methods_list_with_annotation(cls, annotation_cls, search_supers, ignore_access).toArray(crate::org::apache::commons::lang3::array_utils::EMPTY_METHOD_ARRAY);
	}

	/// Gets the hierarchy of overridden methods down to {@code result} respecting generics.
	/// @param method lowest to consider.
	/// @param interfacesBehavior whether to search interfaces, {@code null} {@code implies} false.
	/// @return a {@code Set<Method>} in ascending order from subclass to superclass.
	/// @throws NullPointerException if the specified method is {@code null}.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	/// @since 3.2
	pub fn get_override_hierarchy(method: &java::lang::reflect::Method, interfaces_behavior: &crate::org::apache::commons::lang3::class_utils::Interfaces) -> java::util::Set {
		Objects::requireNonNull(method, "method");
		/* final */ let result: Set = LinkedHashSet::new();
		result.add(method);
		/* final */ let parameter_types: [Class; _] = method.getParameterTypes();
		/* final */ let declaring_class: Class = method.getDeclaringClass();
		/* final */ let hierarchy: Iterator = ClassUtils::hierarchy(declaring_class, interfaces_behavior).iterator();
		//skip the declaring class :P
		hierarchy.next();
		'hierarchyTraversal: while hierarchy.hasNext() {
			/* final */ let c: Class = hierarchy.next();
			/* final */ let m: Method = crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_matching_accessible_method(c, &method.getName(), parameter_types);
			if m == null {
				continue;
			}
			if Arrays::equals(&m.getParameterTypes(), parameter_types) {
				// matches without generics
				result.add(m);
				continue;
			}
			// necessary to get arguments every time in the case that we are including interfaces
			/* final */ let type_arguments: Map = TypeUtils::get_type_arguments(declaring_class, &m.getDeclaringClass());
			for i in 0..parameter_types.length {
				/* final */ let child_type: Type = TypeUtils::unroll_variables(type_arguments, method.getGenericParameterTypes()[i]);
				/* final */ let parent_type: Type = TypeUtils::unroll_variables(type_arguments, m.getGenericParameterTypes()[i]);
				if !TypeUtils::equals(child_type, parent_type) {
					continue 'hierarchyTraversal;
				}
			}
			result.add(m);
		}
		return result;
	}

	/// Invokes a method whose parameter types match exactly the object type.
	/// <p>
	/// This uses reflection to invoke the method obtained from a call to {@link #getAccessibleMethod(Class, String, Class[])}.
	/// </p>
	/// @param object     invoke method on this object.
	/// @param methodName get method with this name.
	/// @return The value returned by the invoked method.
	/// @throws NoSuchMethodException       Thrown if there is no such accessible method.
	/// @throws IllegalAccessException      Thrown if this found {@code Method} is enforcing Java language access control and the underlying method is
	/// inaccessible.
	/// @throws IllegalArgumentException    Thrown if:
	/// <ul>
	/// <li>the found {@code Method} is an instance method and the specified {@code object} argument is not an instance of
	/// the class or interface declaring the underlying method (or of a subclass or interface implementor);</li>
	/// <li>the number of actual and formal parameters differ;</li>
	/// </ul>
	/// @throws InvocationTargetException   Thrown if the underlying method throws an exception.
	/// @throws NullPointerException        Thrown if the specified {@code object} is null.
	/// @throws ExceptionInInitializerError Thrown if the initialization provoked by this method fails.
	/// @since 3.4
	pub fn invoke_exact_method(object: &java::lang::Object, method_name: &java::lang::String) -> java::lang::Object {
		return crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::invoke_exact_method(object, method_name, crate::org::apache::commons::lang3::array_utils::EMPTY_OBJECT_ARRAY, null);
	}

	/// Invokes a method whose parameter types match exactly the object types.
	/// <p>
	/// This uses reflection to invoke the method obtained from a call to {@link #getAccessibleMethod(Class, String, Class[])}.
	/// </p>
	/// @param object     invoke method on this object.
	/// @param methodName get method with this name.
	/// @param args       use these arguments - treat null as empty array.
	/// @return The value returned by the invoked method.
	/// @throws NoSuchMethodException       Thrown if there is no such accessible method.
	/// @throws IllegalAccessException      Thrown if this found {@code Method} is enforcing Java language access control and the underlying method is
	/// inaccessible.
	/// @throws IllegalArgumentException    Thrown if:
	/// <ul>
	/// <li>the found {@code Method} is an instance method and the specified {@code object} argument is not an instance of
	/// the class or interface declaring the underlying method (or of a subclass or interface implementor);</li>
	/// <li>the number of actual and formal parameters differ;</li>
	/// <li>an unwrapping conversion for primitive arguments fails; or</li>
	/// <li>after possible unwrapping, a parameter value can't be converted to the corresponding formal parameter type by a
	/// method invocation conversion.</li>
	/// </ul>
	/// @throws InvocationTargetException   Thrown if the underlying method throws an exception.
	/// @throws NullPointerException        Thrown if the specified {@code object} is null.
	/// @throws ExceptionInInitializerError Thrown if the initialization provoked by this method fails.
	pub fn invoke_exact_method(object: &java::lang::Object, method_name: &java::lang::String, args: &[java::lang::Object]) -> java::lang::Object {
		/* final */ let actuals: [Object; _] = ArrayUtils::null_to_empty(args);
		return crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::invoke_exact_method(object, method_name, actuals, &ClassUtils::to_class(actuals));
	}

	/// Invokes a method whose parameter types match exactly the parameter types given.
	/// <p>
	/// This uses reflection to invoke the method obtained from a call to {@link #getAccessibleMethod(Class, String, Class[])}.
	/// </p>
	/// @param object         Invokes a method on this object.
	/// @param methodName     Gets a method with this name.
	/// @param args           Method arguments - treat null as empty array.
	/// @param parameterTypes Match these parameters - treat {@code null} as empty array.
	/// @return The value returned by the invoked method.
	/// @throws NoSuchMethodException       Thrown if there is no such accessible method.
	/// @throws IllegalAccessException      Thrown if this found {@code Method} is enforcing Java language access control and the underlying method is
	/// inaccessible.
	/// @throws IllegalArgumentException    Thrown if:
	/// <ul>
	/// <li>the found {@code Method} is an instance method and the specified {@code object} argument is not an instance of
	/// the class or interface declaring the underlying method (or of a subclass or interface implementor);</li>
	/// <li>the number of actual and formal parameters differ;</li>
	/// <li>an unwrapping conversion for primitive arguments fails; or</li>
	/// <li>after possible unwrapping, a parameter value can't be converted to the corresponding formal parameter type by a
	/// method invocation conversion.</li>
	/// </ul>
	/// @throws InvocationTargetException   Thrown if the underlying method throws an exception.
	/// @throws NullPointerException        Thrown if the specified {@code object} is null.
	/// @throws ExceptionInInitializerError Thrown if the initialization provoked by this method fails.
	pub fn invoke_exact_method(object: &java::lang::Object, method_name: &java::lang::String, args: &[java::lang::Object], parameter_types: &[java::lang::Class]) -> java::lang::Object {
		/* final */ let cls: Class = Objects::requireNonNull(object, "object").getClass();
		/* final */ let param_types: [Class; _] = ArrayUtils::null_to_empty(parameter_types);
		/* final */ let method: Method = crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_accessible_method(cls, method_name, param_types);
		crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::require_non_null(method, cls, method_name, param_types)?;
		return method.invoke(object, &ArrayUtils::null_to_empty(args));
	}

	/// Invokes a {@code static} method whose parameter types match exactly the object types.
	/// <p>
	/// This uses reflection to invoke the method obtained from a call to {@link #getAccessibleMethod(Class, String, Class[])}.
	/// </p>
	/// @param cls        invoke static method on this class.
	/// @param methodName get method with this name.
	/// @param args       use these arguments - treat {@code null} as empty array.
	/// @return The value returned by the invoked method.
	/// @throws NoSuchMethodException       Thrown if there is no such accessible method.
	/// @throws IllegalAccessException      Thrown if this found {@code Method} is enforcing Java language access control and the underlying method is
	/// inaccessible.
	/// @throws IllegalArgumentException    Thrown if:
	/// <ul>
	/// <li>the found {@code Method} is an instance method and the specified {@code object} argument is not an instance of
	/// the class or interface declaring the underlying method (or of a subclass or interface implementor);</li>
	/// <li>the number of actual and formal parameters differ;</li>
	/// <li>an unwrapping conversion for primitive arguments fails; or</li>
	/// <li>after possible unwrapping, a parameter value can't be converted to the corresponding formal parameter type by a
	/// method invocation conversion.</li>
	/// </ul>
	/// @throws InvocationTargetException   Thrown if the underlying method throws an exception.
	/// @throws ExceptionInInitializerError Thrown if the initialization provoked by this method fails.
	pub fn invoke_exact_static_method(cls: &java::lang::Class, method_name: &java::lang::String, args: &[java::lang::Object]) -> java::lang::Object {
		/* final */ let actuals: [Object; _] = ArrayUtils::null_to_empty(args);
		return crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::invoke_exact_static_method(cls, method_name, actuals, &ClassUtils::to_class(actuals));
	}

	/// Invokes a {@code static} method whose parameter types match exactly the parameter types given.
	/// <p>
	/// This uses reflection to invoke the method obtained from a call to {@link #getAccessibleMethod(Class, String, Class[])}.
	/// </p>
	/// @param cls            invoke static method on this class.
	/// @param methodName     get method with this name.
	/// @param args           use these arguments - treat {@code null} as empty array.
	/// @param parameterTypes match these parameters - treat {@code null} as empty array.
	/// @return The value returned by the invoked method.
	/// @throws NoSuchMethodException       Thrown if there is no such accessible method.
	/// @throws IllegalAccessException      Thrown if this found {@code Method} is enforcing Java language access control and the underlying method is
	/// inaccessible.
	/// @throws IllegalArgumentException    Thrown if:
	/// <ul>
	/// <li>the found {@code Method} is an instance method and the specified {@code object} argument is not an instance of
	/// the class or interface declaring the underlying method (or of a subclass or interface implementor);</li>
	/// <li>the number of actual and formal parameters differ;</li>
	/// <li>an unwrapping conversion for primitive arguments fails; or</li>
	/// <li>after possible unwrapping, a parameter value can't be converted to the corresponding formal parameter type by a
	/// method invocation conversion.</li>
	/// </ul>
	/// @throws InvocationTargetException   Thrown if the underlying method throws an exception.
	/// @throws ExceptionInInitializerError Thrown if the initialization provoked by this method fails.
	pub fn invoke_exact_static_method(cls: &java::lang::Class, method_name: &java::lang::String, args: &[java::lang::Object], parameter_types: &[java::lang::Class]) -> java::lang::Object {
		/* final */ let param_types: [Class; _] = ArrayUtils::null_to_empty(parameter_types);
		/* final */ let method: Method = crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_accessible_method(cls, method_name, &ArrayUtils::null_to_empty(param_types));
		crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::require_non_null(method, cls, method_name, param_types)?;
		return method.invoke(null, &ArrayUtils::null_to_empty(args));
	}

	/// Invokes a named method without parameters.
	/// <p>
	/// This is a convenient wrapper for
	/// {@link #invokeMethod(Object object, boolean forceAccess, String methodName, Object[] args, Class[] parameterTypes)}.
	/// </p>
	/// @param object invoke method on this object.
	/// @param forceAccess force access to invoke method even if it's not accessible.
	/// @param methodName get method with this name.
	/// @return The value returned by the invoked method.
	/// @throws NoSuchMethodException       Thrown if there is no such accessible method.
	/// @throws IllegalAccessException      Thrown if this found {@code Method} is enforcing Java language access control and the underlying method is
	/// inaccessible.
	/// @throws IllegalArgumentException    Thrown if:
	/// <ul>
	/// <li>the found {@code Method} is an instance method and the specified {@code object} argument is not an instance of
	/// the class or interface declaring the underlying method (or of a subclass or interface implementor);</li>
	/// <li>the number of actual and formal parameters differ;</li>
	/// <li>an unwrapping conversion for primitive arguments fails; or</li>
	/// <li>after possible unwrapping, a parameter value can't be converted to the corresponding formal parameter type by a
	/// method invocation conversion.</li>
	/// </ul>
	/// @throws InvocationTargetException   Thrown if the underlying method throws an exception.
	/// @throws NullPointerException        Thrown if the specified {@code object} is null.
	/// @throws ExceptionInInitializerError Thrown if the initialization provoked by this method fails.
	/// @see SecurityManager#checkPermission
	/// @since 3.5
	pub fn invoke_method(object: &java::lang::Object, force_access: bool, method_name: &java::lang::String) -> java::lang::Object {
		return crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::invoke_method(object, force_access, method_name, crate::org::apache::commons::lang3::array_utils::EMPTY_OBJECT_ARRAY, null);
	}

	/// Invokes a named method whose parameter type matches the object type.
	/// <p>
	/// This method supports calls to methods taking primitive parameters
	/// via passing in wrapping classes. So, for example, a {@link Boolean} object
	/// would match a {@code boolean} primitive.
	/// </p>
	/// <p>
	/// This is a convenient wrapper for
	/// {@link #invokeMethod(Object object, boolean forceAccess, String methodName, Object[] args, Class[] parameterTypes)}.
	/// </p>
	/// @param object invoke method on this object.
	/// @param forceAccess force access to invoke method even if it's not accessible.
	/// @param methodName get method with this name.
	/// @param args use these arguments - treat null as empty array.
	/// @return The value returned by the invoked method.
	/// @throws NoSuchMethodException       Thrown if there is no such accessible method.
	/// @throws IllegalAccessException      Thrown if this found {@code Method} is enforcing Java language access control and the underlying method is
	/// inaccessible.
	/// @throws IllegalArgumentException    Thrown if:
	/// <ul>
	/// <li>the found {@code Method} is an instance method and the specified {@code object} argument is not an instance of
	/// the class or interface declaring the underlying method (or of a subclass or interface implementor);</li>
	/// <li>the number of actual and formal parameters differ;</li>
	/// <li>an unwrapping conversion for primitive arguments fails; or</li>
	/// <li>after possible unwrapping, a parameter value can't be converted to the corresponding formal parameter type by a
	/// method invocation conversion.</li>
	/// </ul>
	/// @throws InvocationTargetException   Thrown if the underlying method throws an exception.
	/// @throws NullPointerException        Thrown if the specified {@code object} is null.
	/// @throws ExceptionInInitializerError Thrown if the initialization provoked by this method fails.
	/// @see SecurityManager#checkPermission
	/// @since 3.5
	pub fn invoke_method(object: &java::lang::Object, force_access: bool, method_name: &java::lang::String, args: &[java::lang::Object]) -> java::lang::Object {
		/* final */ let actuals: [Object; _] = ArrayUtils::null_to_empty(args);
		return crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::invoke_method(object, force_access, method_name, actuals, &ClassUtils::to_class(actuals));
	}

	/// Invokes a named method whose parameter type matches the object type.
	/// <p>
	/// This method supports calls to methods taking primitive parameters
	/// via passing in wrapping classes. So, for example, a {@link Boolean} object
	/// would match a {@code boolean} primitive.
	/// </p>
	/// @param object invoke method on this object.
	/// @param forceAccess force access to invoke method even if it's not accessible.
	/// @param methodName get method with this name.
	/// @param args use these arguments - treat null as empty array.
	/// @param parameterTypes match these parameters - treat null as empty array.
	/// @return The value returned by the invoked method.
	/// @throws NoSuchMethodException       Thrown if there is no such accessible method.
	/// @throws IllegalAccessException      Thrown if this found {@code Method} is enforcing Java language access control and the underlying method is
	/// inaccessible.
	/// @throws IllegalArgumentException    Thrown if:
	/// <ul>
	/// <li>the found {@code Method} is an instance method and the specified {@code object} argument is not an instance of
	/// the class or interface declaring the underlying method (or of a subclass or interface implementor);</li>
	/// <li>the number of actual and formal parameters differ;</li>
	/// <li>an unwrapping conversion for primitive arguments fails; or</li>
	/// <li>after possible unwrapping, a parameter value can't be converted to the corresponding formal parameter type by a
	/// method invocation conversion.</li>
	/// </ul>
	/// @throws InvocationTargetException   Thrown if the underlying method throws an exception.
	/// @throws NullPointerException        Thrown if the specified {@code object} is null.
	/// @throws ExceptionInInitializerError Thrown if the initialization provoked by this method fails.
	/// @see SecurityManager#checkPermission
	/// @since 3.5
	pub fn invoke_method(object: &java::lang::Object, force_access: bool, method_name: &java::lang::String, args: &[java::lang::Object], parameter_types: &[java::lang::Class]) -> java::lang::Object {
		/* final */ let cls: Class = Objects::requireNonNull(object, "object").getClass();
		/* final */ let param_types: [Class; _] = ArrayUtils::null_to_empty(parameter_types);
		/* final */ let method: Method = crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_invoke_method(force_access, method_name, param_types, cls)?;
		crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::require_non_null(method, cls, method_name, param_types)?;
		return method.invoke(object, &crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::to_var_args(method, &ArrayUtils::null_to_empty(args)));
	}

	/// Invokes a named method without parameters.
	/// <p>
	/// This method delegates the method search to {@link #getMatchingAccessibleMethod(Class, String, Class[])}.
	/// </p>
	/// <p>
	/// This is a convenient wrapper for
	/// {@link #invokeMethod(Object object, String methodName, Object[] args, Class[] parameterTypes)}.
	/// </p>
	/// @param object invoke method on this object.
	/// @param methodName get method with this name.
	/// @return The value returned by the invoked method.
	/// @throws NoSuchMethodException if there is no such accessible method.
	/// @throws InvocationTargetException wraps an exception thrown by the method invoked.
	/// @throws IllegalAccessException if the requested method is not accessible via reflection.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	/// @since 3.4
	pub fn invoke_method(object: &java::lang::Object, method_name: &java::lang::String) -> java::lang::Object {
		return crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::invoke_method(object, method_name, crate::org::apache::commons::lang3::array_utils::EMPTY_OBJECT_ARRAY, null);
	}

	/// Invokes a named method whose parameter type matches the object type.
	/// <p>
	/// This method delegates the method search to {@link #getMatchingAccessibleMethod(Class, String, Class[])}.
	/// </p>
	/// <p>
	/// This method supports calls to methods taking primitive parameters
	/// via passing in wrapping classes. So, for example, a {@link Boolean} object
	/// would match a {@code boolean} primitive.
	/// </p>
	/// <p>
	/// This is a convenient wrapper for
	/// {@link #invokeMethod(Object object, String methodName, Object[] args, Class[] parameterTypes)}.
	/// </p>
	/// @param object invoke method on this object.
	/// @param methodName get method with this name.
	/// @param args use these arguments - treat null as empty array.
	/// @return The value returned by the invoked method.
	/// @throws NoSuchMethodException if there is no such accessible method.
	/// @throws InvocationTargetException wraps an exception thrown by the method invoked.
	/// @throws IllegalAccessException if the requested method is not accessible via reflection.
	/// @throws NullPointerException if the object or method name are {@code null}.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	pub fn invoke_method(object: &java::lang::Object, method_name: &java::lang::String, args: &[java::lang::Object]) -> java::lang::Object {
		/* final */ let actuals: [Object; _] = ArrayUtils::null_to_empty(args);
		return crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::invoke_method(object, method_name, actuals, &ClassUtils::to_class(actuals));
	}

	/// Invokes a named method whose parameter type matches the object type.
	/// <p>
	/// This method delegates the method search to {@link #getMatchingAccessibleMethod(Class, String, Class[])}.
	/// </p>
	/// <p>
	/// This method supports calls to methods taking primitive parameters
	/// via passing in wrapping classes. So, for example, a {@link Boolean} object
	/// would match a {@code boolean} primitive.
	/// </p>
	/// @param object invoke method on this object.
	/// @param methodName get method with this name.
	/// @param args use these arguments - treat null as empty array.
	/// @param parameterTypes match these parameters - treat null as empty array.
	/// @return The value returned by the invoked method.
	/// @throws NoSuchMethodException       Thrown if there is no such accessible method.
	/// @throws IllegalAccessException      Thrown if this found {@code Method} is enforcing Java language access control and the underlying method is
	/// inaccessible.
	/// @throws IllegalArgumentException    Thrown if:
	/// <ul>
	/// <li>the found {@code Method} is an instance method and the specified {@code object} argument is not an instance of
	/// the class or interface declaring the underlying method (or of a subclass or interface implementor);</li>
	/// <li>the number of actual and formal parameters differ;</li>
	/// <li>an unwrapping conversion for primitive arguments fails; or</li>
	/// <li>after possible unwrapping, a parameter value can't be converted to the corresponding formal parameter type by a
	/// method invocation conversion.</li>
	/// </ul>
	/// @throws InvocationTargetException   Thrown if the underlying method throws an exception.
	/// @throws NullPointerException        Thrown if the specified {@code object} is null.
	/// @throws ExceptionInInitializerError Thrown if the initialization provoked by this method fails.
	/// @see SecurityManager#checkPermission
	pub fn invoke_method(object: &java::lang::Object, method_name: &java::lang::String, args: &[java::lang::Object], parameter_types: &[java::lang::Class]) -> java::lang::Object {
		return crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::invoke_method(object, false, method_name, args, parameter_types)?;
	}

	/// Invokes a named {@code static} method whose parameter type matches the object type.
	/// <p>
	/// This method delegates the method search to {@link #getMatchingAccessibleMethod(Class, String, Class[])}.
	/// </p>
	/// <p>
	/// This method supports calls to methods taking primitive parameters
	/// via passing in wrapping classes. So, for example, a {@link Boolean} class
	/// would match a {@code boolean} primitive.
	/// </p>
	/// <p>
	/// This is a convenient wrapper for
	/// {@link #invokeStaticMethod(Class, String, Object[], Class[])}.
	/// </p>
	/// @param cls invoke static method on this class.
	/// @param methodName get method with this name.
	/// @param args use these arguments - treat {@code null} as empty array.
	/// @return The value returned by the invoked method.
	/// @throws NoSuchMethodException       Thrown if there is no such accessible method.
	/// @throws IllegalAccessException      Thrown if this found {@code Method} is enforcing Java language access control and the underlying method is
	/// inaccessible.
	/// @throws IllegalArgumentException    Thrown if:
	/// <ul>
	/// <li>the found {@code Method} is an instance method and the specified {@code object} argument is not an instance of
	/// the class or interface declaring the underlying method (or of a subclass or interface implementor);</li>
	/// <li>the number of actual and formal parameters differ;</li>
	/// <li>an unwrapping conversion for primitive arguments fails; or</li>
	/// <li>after possible unwrapping, a parameter value can't be converted to the corresponding formal parameter type by a
	/// method invocation conversion.</li>
	/// </ul>
	/// @throws InvocationTargetException   Thrown if the underlying method throws an exception.
	/// @throws ExceptionInInitializerError Thrown if the initialization provoked by this method fails.
	/// @see SecurityManager#checkPermission
	pub fn invoke_static_method(cls: &java::lang::Class, method_name: &java::lang::String, args: &[java::lang::Object]) -> java::lang::Object {
		/* final */ let actuals: [Object; _] = ArrayUtils::null_to_empty(args);
		return crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::invoke_static_method(cls, method_name, actuals, &ClassUtils::to_class(actuals));
	}

	/// Invokes a named {@code static} method whose parameter type matches the object type.
	/// <p>
	/// This method delegates the method search to {@link #getMatchingAccessibleMethod(Class, String, Class[])}.
	/// </p>
	/// <p>
	/// This method supports calls to methods taking primitive parameters
	/// via passing in wrapping classes. So, for example, a {@link Boolean} class
	/// would match a {@code boolean} primitive.
	/// </p>
	/// @param cls invoke static method on this class.
	/// @param methodName get method with this name.
	/// @param args use these arguments - treat {@code null} as empty array.
	/// @param parameterTypes match these parameters - treat {@code null} as empty array.
	/// @return The value returned by the invoked method.
	/// @throws NoSuchMethodException       Thrown if there is no such accessible method.
	/// @throws IllegalAccessException      Thrown if this found {@code Method} is enforcing Java language access control and the underlying method is
	/// inaccessible.
	/// @throws IllegalArgumentException    Thrown if:
	/// <ul>
	/// <li>the found {@code Method} is an instance method and the specified {@code object} argument is not an instance of
	/// the class or interface declaring the underlying method (or of a subclass or interface implementor);</li>
	/// <li>the number of actual and formal parameters differ;</li>
	/// <li>an unwrapping conversion for primitive arguments fails; or</li>
	/// <li>after possible unwrapping, a parameter value can't be converted to the corresponding formal parameter type by a
	/// method invocation conversion.</li>
	/// </ul>
	/// @throws InvocationTargetException   Thrown if the underlying method throws an exception.
	/// @throws ExceptionInInitializerError Thrown if the initialization provoked by this method fails.
	/// @see SecurityManager#checkPermission
	pub fn invoke_static_method(cls: &java::lang::Class, method_name: &java::lang::String, args: &[java::lang::Object], parameter_types: &[java::lang::Class]) -> java::lang::Object {
		/* final */ let param_types: [Class; _] = ArrayUtils::null_to_empty(parameter_types);
		/* final */ let method: Method = crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::get_matching_accessible_method(cls, method_name, param_types);
		crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::require_non_null(method, cls, method_name, param_types)?;
		return method.invoke(null, &crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::to_var_args(method, &ArrayUtils::null_to_empty(args)));
	}

	fn require_non_null(method: &java::lang::reflect::Method, cls: &java::lang::Class, method_name: &java::lang::String, parameter_types: &[java::lang::Class]) -> java::lang::reflect::Method {
		if method == null {
			return Err(NoSuchMethodException::new(&String::format("No method: %s.%s(%s)", &ClassUtils::get_name(cls), method_name, &Streams::of(parameter_types).map(ClassUtils::getName).collect(&LangCollectors::joining(", ")))));
		}
		return method;
	}

	fn to_var_args(executable: &java::lang::reflect::Executable, args: &[java::lang::Object]) -> &[java::lang::Object] {
		return if executable.isVarArgs() { crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils::to_var_args(args, &executable.getParameterTypes())? } else { args };
	}

	/// Gets an array of arguments in the canonical form, given an arguments array passed to a varargs method, for example an array with the declared number of
	/// parameters, and whose last parameter is an array of the varargs type.
	/// <p>
	/// We follow the <a href="https://docs.oracle.com/javase/specs/jls/se21/html/jls-5.html#jls-5.1.2">JLS 5.1.2. Widening Primitive Conversion</a> rules.
	/// </p>
	/// @param args                 the array of arguments passed to the varags method.
	/// @param methodParameterTypes the declared array of method parameter types.
	/// @return an array of the variadic arguments passed to the method.
	/// @throws NoSuchMethodException       Thrown if the constructor could not be found.
	/// @throws IllegalAccessException      Thrown if this {@code Constructor} object is enforcing Java language access control and the underlying constructor is
	/// inaccessible.
	/// @throws IllegalArgumentException    Thrown if the number of actual and formal parameters differ; if an unwrapping conversion for primitive arguments
	/// fails; or if, after possible unwrapping, a parameter value cannot be converted to the corresponding formal parameter
	/// type by a method invocation conversion; if this constructor pertains to an enum type.
	/// @throws InstantiationException      Thrown if a class that declares the underlying constructor represents an abstract class.
	/// @throws InvocationTargetException   Thrown if an underlying constructor throws an exception.
	/// @throws ExceptionInInitializerError Thrown if an initialization provoked by this method fails.
	/// @see <a href="https://docs.oracle.com/javase/specs/jls/se21/html/jls-5.html#jls-5.1.2">JLS 5.1.2. Widening Primitive Conversion</a>
	fn to_var_args(args: &[java::lang::Object], method_parameter_types: &[java::lang::Class]) -> &[java::lang::Object] {
		/* final */ let mpt_length: i32 = method_parameter_types.length;
		if args.length == mpt_length {
			/* final */ let last_arg: Object = args[args.length - 1];
			if last_arg == null || last_arg.getClass().equals(method_parameter_types[mpt_length - 1]) {
				// The args array is already in the canonical form for the method.
				return args;
			}
		}
		// Construct a new array matching the method's declared parameter types.
		// Copy the normal (non-varargs) parameters
		/* final */ let new_args: [Object; _] = ArrayUtils::arraycopy(args, 0, 0, mpt_length - 1, || [None; mpt_length]);
		// Construct a new array for the variadic parameters
		/* final */ let var_arg_component_type: Class = method_parameter_types[mpt_length - 1].getComponentType();
		/* final */ let var_arg_component_wrapped_type: Class = ClassUtils::primitive_to_wrapper(var_arg_component_type);
		/* final */ let var_arg_length: i32 = args.length - mpt_length + 1;
		// Copy the variadic arguments into the varargs array, converting types if needed.
		let mut var_args_array: Object = Array::newInstance(var_arg_component_wrapped_type, var_arg_length);
		/* final */ let primitive_or_wrapper: bool = ClassUtils::is_primitive_or_wrapper(var_arg_component_wrapped_type);
		for i in 0..var_arg_length {
			/* final */ let arg: Object = args[mpt_length - 1 + i];
			let r0 = 'try0: {
				Array::set(var_args_array, i, if primitive_or_wrapper { var_arg_component_wrapped_type.getConstructor(&ClassUtils::wrapper_to_primitive(var_arg_component_wrapped_type)).newInstance(arg) } else { var_arg_component_wrapped_type.cast(arg) });
				break 'try0 Ok(());
			};
			match r0 {
				Err(e) if java::lang::instance_of::<InstantiationException>(e) => {
					break 'try0 Err(IllegalArgumentException::new("Cannot convert vararg #" + i, e));
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		if var_arg_component_type.isPrimitive() {
			// unbox from wrapper type to primitive type
			var_args_array = ArrayUtils::to_primitive(var_args_array);
		}
		// Store the varargs array in the last position of the array to return
		new_args[mpt_length - 1] = var_args_array;
		// Return the canonical varargs array.
		return new_args;
	}

	pub fn new() -> crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils {
		let mut self_ = MethodUtils;
	// empty
		self_
	}
}

static METHOD_BY_SIGNATURE: java::util::Comparator = Comparator::comparing(Method::toString);