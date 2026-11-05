use java::lang::invoke::MethodHandle;
use java::lang::invoke::MethodHandleProxies;
use java::lang::invoke::MethodHandles;
use java::lang::reflect::Method;
use java::util::Objects;
use java::util::function::BiConsumer;
use java::util::function::BiFunction;
use java::util::function::Function;
use java::util::function::Supplier;
use crate::org::apache::commons::lang3::exception::unchecked_illegal_access_exception::UncheckedIllegalAccessException;

/// Converts {@link Method} objects to lambdas.
/// <p>
/// More specifically, produces instances of single-method interfaces which redirect calls to methods; see
/// {@link #asInterfaceInstance(Class, Method)}.
/// </p>
/// <h2>Calling supplier methods with no arguments</h2>
/// <p>
/// If the interface's single-method defines no arguments, use {@link #asFunction(Method)} and then apply the function
/// passing in the object to receive the method call.
/// </p>
/// <p>
/// For example to invoke {@link String#length()}:
/// </p>
/// <pre>{@code
/// final Method method = String.class.getMethod("length");
/// final Function<String, Integer> function = MethodInvokers.asFunction(method);
/// assertEquals(3, function.apply("ABC"));
/// }</pre>
/// <h2>Calling function methods with one argument</h2>
/// <p>
/// If the interface's single-method defines one argument, use {@link #asBiFunction(Method)} and then apply the function
/// passing in the object to receive the method call. The second argument to the function is the only argument to the
/// method.
/// </p>
/// <p>
/// For example to invoke {@link String#charAt(int)}:
/// </p>
/// <pre>{@code
/// final Method method = String.class.getMethod("charAt", int.class);
/// final BiFunction<String, Integer, Character> function = MethodInvokers.asBiFunction(method);
/// assertEquals('C', function.apply("ABC", 2));
/// }</pre>
/// @since 3.13.0
pub struct MethodInvokers;

impl MethodInvokers {
	/// Produces a {@link BiConsumer} for a given <em>consumer</em> Method. For example, a classic setter method (as opposed
	/// to a fluent setter). You call the BiConsumer with two arguments: (1) the object receiving the method call, and (2)
	/// the method argument.
	/// @param <T> the type of the first argument to the operation: The type containing the Method.
	/// @param <U> the type of the second argument to the operation: The type of the method argument.
	/// @param method the method to invoke.
	/// @return a correctly-typed wrapper for the given target.
	pub fn as_bi_consumer<T, U>(method: &java::lang::reflect::Method) -> java::util::function::BiConsumer {
		return crate::org::apache::commons::lang3::function::method_invokers::MethodInvokers::as_interface_instance(java::lang::class_of::<BiConsumer>(), method);
	}

	/// Produces a {@link BiFunction} for a given a <em>function</em> Method. You call the BiFunction with two arguments: (1)
	/// the object receiving the method call, and (2) the method argument. The BiFunction return type must match the method's
	/// return type.
	/// <p>
	/// For example to invoke {@link String#charAt(int)}:
	/// </p>
	/// <pre>{@code
	/// final Method method = String.class.getMethod("charAt", int.class);
	/// final BiFunction<String, Integer, Character> function = MethodInvokers.asBiFunction(method);
	/// assertEquals('C', function.apply("ABC", 2));
	/// }</pre>
	/// @param <T> the type of the first argument to the function: The type containing the method.
	/// @param <U> the type of the second argument to the function: the method argument type.
	/// @param <R> the type of the result of the function: The method return type.
	/// @param method the method to invoke.
	/// @return a correctly-typed wrapper for the given target.
	pub fn as_bi_function<T, U, R>(method: &java::lang::reflect::Method) -> java::util::function::BiFunction {
		return crate::org::apache::commons::lang3::function::method_invokers::MethodInvokers::as_interface_instance(java::lang::class_of::<BiFunction>(), method);
	}

	/// Produces a {@link FailableBiConsumer} for a given <em>consumer</em> Method. For example, a classic setter method (as
	/// opposed to a fluent setter). You call the FailableBiConsumer with two arguments: (1) the object receiving the method
	/// call, and (2) the method argument.
	/// @param <T> the type of the first argument to the operation: The type containing the Method.
	/// @param <U> the type of the second argument to the operation: The type of the method argument.
	/// @param method the method to invoke.
	/// @return a correctly-typed wrapper for the given target.
	pub fn as_failable_bi_consumer<T, U>(method: &java::lang::reflect::Method) -> crate::org::apache::commons::lang3::function::failable_bi_consumer::FailableBiConsumer {
		return crate::org::apache::commons::lang3::function::method_invokers::MethodInvokers::as_interface_instance(java::lang::class_of::<FailableBiConsumer>(), method);
	}

	/// Produces a {@link FailableBiFunction} for a given a <em>function</em> Method. You call the FailableBiFunction with
	/// two arguments: (1) the object receiving the method call, and (2) the method argument. The BiFunction return type must
	/// match the method's return type.
	/// @param <T> the type of the first argument to the function: The type containing the method.
	/// @param <U> the type of the second argument to the function: the method argument type.
	/// @param <R> the type of the result of the function: The method return type.
	/// @param method the method to invoke.
	/// @return a correctly-typed wrapper for the given target.
	pub fn as_failable_bi_function<T, U, R>(method: &java::lang::reflect::Method) -> crate::org::apache::commons::lang3::function::failable_bi_function::FailableBiFunction {
		return crate::org::apache::commons::lang3::function::method_invokers::MethodInvokers::as_interface_instance(java::lang::class_of::<FailableBiFunction>(), method);
	}

	/// Produces a {@link FailableFunction} for a given a <em>supplier</em> Method. You call the Function with one argument:
	/// the object receiving the method call. The FailableFunction return type must match the method's return type.
	/// @param <T> the type of the first argument to the function: The type containing the method.
	/// @param <R> the type of the result of the function: The method return type.
	/// @param method the method to invoke.
	/// @return a correctly-typed wrapper for the given target.
	pub fn as_failable_function<T, R>(method: &java::lang::reflect::Method) -> crate::org::apache::commons::lang3::function::failable_function::FailableFunction {
		return crate::org::apache::commons::lang3::function::method_invokers::MethodInvokers::as_interface_instance(java::lang::class_of::<FailableFunction>(), method);
	}

	/// Produces a {@link FailableSupplier} for a given a <em>supplier</em> Method. The FailableSupplier return type must
	/// match the method's return type.
	/// <p>
	/// Only works with static methods.
	/// </p>
	/// @param <R> The Method return type.
	/// @param method the method to invoke.
	/// @return a correctly-typed wrapper for the given target.
	pub fn as_failable_supplier<R>(method: &java::lang::reflect::Method) -> crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier {
		return crate::org::apache::commons::lang3::function::method_invokers::MethodInvokers::as_interface_instance(java::lang::class_of::<FailableSupplier>(), method);
	}

	/// Produces a {@link Function} for a given a <em>supplier</em> Method. You call the Function with one argument: the
	/// object receiving the method call. The Function return type must match the method's return type.
	/// <p>
	/// For example to invoke {@link String#length()}:
	/// </p>
	/// <pre>{@code
	/// final Method method = String.class.getMethod("length");
	/// final Function<String, Integer> function = MethodInvokers.asFunction(method);
	/// assertEquals(3, function.apply("ABC"));
	/// }</pre>
	/// @param <T> the type of the first argument to the function: The type containing the method.
	/// @param <R> the type of the result of the function: The method return type.
	/// @param method the method to invoke.
	/// @return a correctly-typed wrapper for the given target.
	pub fn as_function<T, R>(method: &java::lang::reflect::Method) -> java::util::function::Function {
		return crate::org::apache::commons::lang3::function::method_invokers::MethodInvokers::as_interface_instance(java::lang::class_of::<Function>(), method);
	}

	/// Produces an instance of the given single-method interface which redirects its calls to the given method.
	/// <p>
	/// For the definition of "single-method", see {@link MethodHandleProxies#asInterfaceInstance(Class, MethodHandle)}.
	/// </p>
	/// @param <T> The interface type.
	/// @param interfaceClass a class object representing {@code T}.
	/// @param method the method to invoke.
	/// @return a correctly-typed wrapper for the given target.
	/// @see MethodHandleProxies#asInterfaceInstance(Class, MethodHandle)
	pub fn as_interface_instance<T>(interface_class: &java::lang::Class, method: &java::lang::reflect::Method) -> T {
		return MethodHandleProxies::asInterfaceInstance(&Objects::requireNonNull(interface_class, "interfaceClass"), &crate::org::apache::commons::lang3::function::method_invokers::MethodInvokers::unreflect_unchecked(method)?);
	}

	/// Produces a {@link Supplier} for a given a <em>supplier</em> Method. The Supplier return type must match the method's
	/// return type.
	/// <p>
	/// Only works with static methods.
	/// </p>
	/// @param <R> The Method return type.
	/// @param method the method to invoke.
	/// @return a correctly-typed wrapper for the given target.
	pub fn as_supplier<R>(method: &java::lang::reflect::Method) -> java::util::function::Supplier {
		return crate::org::apache::commons::lang3::function::method_invokers::MethodInvokers::as_interface_instance(java::lang::class_of::<Supplier>(), method)?;
	}

	/// Throws NullPointerException if {@code method} is {@code null}.
	/// @param method The method to test.
	/// @return The given method.
	/// @throws NullPointerException if {@code method} is {@code null}.
	fn require_method(method: &java::lang::reflect::Method) -> java::lang::reflect::Method {
		return Objects::requireNonNull(method, "method");
	}

	fn unreflect(method: &java::lang::reflect::Method) -> java::lang::invoke::MethodHandle {
		return MethodHandles::lookup().unreflect(&crate::org::apache::commons::lang3::function::method_invokers::MethodInvokers::require_method(method));
	}

	fn unreflect_unchecked(method: &java::lang::reflect::Method) -> java::lang::invoke::MethodHandle {
		let r0 = 'try0: {
			return match crate::org::apache::commons::lang3::function::method_invokers::MethodInvokers::unreflect(method) {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			};
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<IllegalAccessException>(e) => {
				break 'try0 Err(UncheckedIllegalAccessException::new(e));
			},
			Err(_) => (),
			Ok(_) => {
				return crate::org::apache::commons::lang3::function::method_invokers::MethodInvokers::unreflect(method)?;
			}
		}
	}

	fn new() -> crate::org::apache::commons::lang3::function::method_invokers::MethodInvokers {
		let mut self_ = MethodInvokers;
	// noop
		self_
	}
}