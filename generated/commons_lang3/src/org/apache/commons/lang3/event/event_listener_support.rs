use java::io::ByteArrayOutputStream;
use java::io::IOException;
use java::io::ObjectInputStream;
use java::io::ObjectOutputStream;
use java::io::Serializable;
use java::lang::reflect::InvocationHandler;
use java::lang::reflect::InvocationTargetException;
use java::lang::reflect::Method;
use java::lang::reflect::Proxy;
use java::util::ArrayList;
use java::util::List;
use java::util::Objects;
use java::util::concurrent::CopyOnWriteArrayList;
use crate::org::apache::commons::lang3::array_utils::ArrayUtils;
use crate::org::apache::commons::lang3::validate::Validate;
use crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils;
use crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer;

/// Manages a list of event listeners of a given generic type. This class provides {@link #addListener(Object)} and {@link #removeListener(Object)} methods for
/// managing listeners, as well as a {@link #fire()} method for firing events to the listeners.
/// <p>
/// For example, to support ActionEvents:
/// </p>
/// <pre>{@code
/// public class MyActionEventSource {
/// private EventListenerSupport<ActionListener> actionListeners = EventListenerSupport.create(ActionListener.class);
/// public void someMethodThatFiresAction() {
/// ActionEvent e = new ActionEvent(this, ActionEvent.ACTION_PERFORMED, "something");
/// actionListeners.fire().actionPerformed(e);
/// }
/// }
/// }</pre>
/// <p>
/// Events are fired
/// <p>
/// Serializing an {@link EventListenerSupport} instance will result in any non-{@link Serializable} listeners being silently dropped.
/// </p>
/// @param <L> the type of event listener that is supported by this proxy.
/// @since 3.0
pub struct EventListenerSupport<L> {
	listeners: java::util::List = CopyOnWriteArrayList::new(),
	proxy: L,
	prototype_array: &[L],
}

impl<L> EventListenerSupport {
	const serialVersionUID: i64 = 3593265990380473632;

	/// Creates an EventListenerSupport object which supports the specified
	/// listener type.
	/// @param <T> the type of the listener interface
	/// @param listenerInterface the type of listener interface that will receive
	/// events posted using this class.
	/// @return an EventListenerSupport object which supports the specified
	/// listener type.
	/// @throws NullPointerException if {@code listenerInterface} is
	/// {@code null}.
	/// @throws IllegalArgumentException if {@code listenerInterface} is
	/// not an interface.
	pub fn create<T>(listener_interface: &java::lang::Class) -> crate::org::apache::commons::lang3::event::event_listener_support::EventListenerSupport {
		return EventListenerSupport::new(listener_interface);
	}

	fn new() -> crate::org::apache::commons::lang3::event::event_listener_support::EventListenerSupport {
		let mut self_ = EventListenerSupport {
			proxy: null,
			prototype_array: null,
			..
		};
		self_
	}

	pub fn new(listener_interface: &java::lang::Class) -> crate::org::apache::commons::lang3::event::event_listener_support::EventListenerSupport {
		let mut self_ = EventListenerSupport::new(listener_interface, &Thread::currentThread().getContextClassLoader());
		self_
	}

	pub fn new(listener_interface: &java::lang::Class, class_loader: &java::lang::ClassLoader) /* thrown(java.lang.IllegalArgumentException) */ -> crate::org::apache::commons::lang3::event::event_listener_support::EventListenerSupport {
		let mut self_ = EventListenerSupport::new();

		Objects::requireNonNull(listener_interface, "listenerInterface");
		Objects::requireNonNull(class_loader, "classLoader");
		Validate::is_true(&listener_interface.isInterface(), "Class %s is not an interface", &listener_interface.getName())?;
		self_.initialize_transient_fields(listener_interface, class_loader);
		self_
	}

	/// Adds an event listener.
	/// <p>
	/// Listeners are called in the order added.
	/// </p>
	/// @param listener the event listener (may not be {@code null}).
	/// @throws NullPointerException if {@code listener} is {@code null}.
	pub fn add_listener(&self, listener: L) {
		self.add_listener(listener, true);
	}

	/// Adds an event listener. Will not add a pre-existing listener object to the list if {@code allowDuplicate} is false.
	/// <p>
	/// Listeners are called in the order added.
	/// </p>
	/// @param listener       the event listener (may not be {@code null}).
	/// @param allowDuplicate the flag for determining if duplicate listener objects are allowed to be registered.
	/// @throws NullPointerException if {@code listener} is {@code null}.
	/// @since 3.5
	pub fn add_listener(&self, listener: L, allow_duplicate: bool) {
		Objects::requireNonNull(listener, "listener");
		if allow_duplicate || !self.listeners.contains(listener) {
			self.listeners.add(listener);
		}
	}

	/// Creates the {@link InvocationHandler} responsible for calling
	/// to the managed listeners. Subclasses can override to provide custom behavior.
	/// @return ProxyInvocationHandler
	fn create_invocation_handler(&self) -> java::lang::reflect::InvocationHandler {
		return ProxyInvocationHandler::new();
	}

	/// Creates the proxy object.
	/// @param listenerInterface the class of the listener interface
	/// @param classLoader the class loader to be used
	fn create_proxy(&mut self, listener_interface: &java::lang::Class, class_loader: &java::lang::ClassLoader) {
		self.proxy = listener_interface.cast(&Proxy::newProxyInstance(class_loader, &[listener_interface], &self.create_invocation_handler()));
	}

	/// Returns a proxy object which can be used to call listener methods on all
	/// of the registered event listeners. All calls made to this proxy will be
	/// forwarded to all registered listeners.
	/// @return a proxy object which can be used to call listener methods on all
	/// of the registered event listeners
	pub fn fire(&self) -> L {
		return self.proxy;
	}

	/// Gets the number of registered listeners.
	/// @return the number of registered listeners.
	fn get_listener_count(&self) -> i32 {
		return self.listeners.size();
	}

	/// Gets an array containing the currently registered listeners.
	/// Modification to this array's elements will have no effect on the
	/// {@link EventListenerSupport} instance.
	/// @return L[]
	pub fn get_listeners(&self) -> &[L] {
		return self.listeners.toArray(self.prototype_array);
	}

	/// Initializes transient fields.
	/// @param listenerInterface the class of the listener interface
	/// @param classLoader the class loader to be used
	fn initialize_transient_fields(&mut self, listener_interface: &java::lang::Class, class_loader: &java::lang::ClassLoader) {
		// Will throw CCE here if not correct
		self.prototypeArray = ArrayUtils::new_instance(listener_interface, 0);
		self.create_proxy(listener_interface, class_loader);
	}

	/// Deserializes the next object into this instance.
	/// @param objectInputStream the input stream
	/// @throws IOException if an IO error occurs
	/// @throws ClassNotFoundException if the class cannot be resolved
	fn read_object(&mut self, object_input_stream: &java::io::ObjectInputStream) /* thrown(java.io.IOException | java.lang.ClassNotFoundException) */ {
		/* final */ let src_listeners: [L; _] = object_input_stream.readObject() as [L; _];
		self.listeners = CopyOnWriteArrayList::new(src_listeners);
		/* final */ let listener_interface: Class = ArrayUtils::get_component_type(src_listeners);
		self.initialize_transient_fields(listener_interface, &Thread::currentThread().getContextClassLoader());
	}

	/// Removes an event listener.
	/// @param listener the event listener (may not be {@code null}).
	/// @throws NullPointerException if {@code listener} is
	/// {@code null}.
	pub fn remove_listener(&self, listener: L) {
		self.listeners.remove(&Objects::requireNonNull(listener, "listener"));
	}

	/// Serializes this instance onto the given ObjectOutputStream.
	/// @param objectOutputStream the output stream
	/// @throws IOException if an IO error occurs
	fn write_object(&self, object_output_stream: &java::io::ObjectOutputStream) /* thrown(java.io.IOException) */ {
		/* final */ let serializable_listeners: ArrayList = ArrayList::new();
		// Don't just rely on instanceof Serializable:
		let mut test_object_output_stream: ObjectOutputStream = ObjectOutputStream::new(ByteArrayOutputStream::new());
		for /* final */ listener in self.listeners {
			let r0 = 'try0: {
				test_object_output_stream.writeObject(listener);
				serializable_listeners.add(listener);
				break 'try0 Ok(());
			};
			match r0 {
				Err(exception) if java::lang::instance_of::<IOException>(exception) => {
					//recreate test stream in case of indeterminate state
					test_object_output_stream = ObjectOutputStream::new(ByteArrayOutputStream::new());
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		// We can reconstitute everything we need from an array of our listeners,
		// which has the additional advantage of typically requiring less storage than a list:
		object_output_stream.writeObject(&serializable_listeners.toArray(self.prototype_array));
	}
}

impl<L> java::io::Serializable for EventListenerSupport<L> {}

/// Invokes listeners through {@link #invoke(Object, Method, Object[])} in the order added to the underlying {@link List}.
struct ProxyInvocationHandler {
	handler: crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer,
}

impl ProxyInvocationHandler {
	pub fn new() -> crate::org::apache::commons::lang3::event::event_listener_support::ProxyInvocationHandler {
		let mut self_ = ProxyInvocationHandler::new(ExceptionUtils::rethrow);
		self_
	}

	pub fn new(handler: &crate::org::apache::commons::lang3::function::failable_consumer::FailableConsumer) -> crate::org::apache::commons::lang3::event::event_listener_support::ProxyInvocationHandler {
		let mut self_ = ProxyInvocationHandler {
			handler: null,
		};

		self_.handler = Objects::requireNonNull(handler);
		self_
	}

	/// Handles an exception thrown by a listener. By default rethrows the given Throwable.
	/// @param t The Throwable
	/// @throws IllegalAccessException thrown by the listener.
	/// @throws IllegalArgumentException thrown by the listener.
	/// @throws InvocationTargetException thrown by the listener.
	/// @since 3.15.0
	fn handle(&self, t: &java::lang::Throwable) /* thrown(java.lang.IllegalAccessException | java.lang.IllegalArgumentException | java.lang.reflect.InvocationTargetException) */ {
		self.handler.accept(t);
	}

	/// Propagates the method call to all registered listeners in place of the proxy listener object.
	/// <p>
	/// Calls listeners in the order added to the underlying {@link List}.
	/// </p>
	/// @param unusedProxy the proxy object representing a listener on which the invocation was called; not used
	/// @param method the listener method that will be called on all of the listeners.
	/// @param args event arguments to propagate to the listeners.
	/// @return the result of the method call
	/// @throws InvocationTargetException if an error occurs
	/// @throws IllegalArgumentException if an error occurs
	/// @throws IllegalAccessException if an error occurs
	pub fn invoke(&self, unused_proxy: &java::lang::Object, method: &java::lang::reflect::Method, args: &[java::lang::Object]) -> java::lang::Object {
		for /* final */ listener in listeners {
			let r0 = 'try0: {
				method.invoke(listener, args);
				break 'try0 Ok(());
			};
			match r0 {
				Err(t) if java::lang::instance_of::<Throwable>(t) => {
					if let Err(e) = self.handle(t) {
						return Err(e);
					};
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		unimplemented!();
	}
}

impl java::lang::reflect::InvocationHandler for ProxyInvocationHandler {}