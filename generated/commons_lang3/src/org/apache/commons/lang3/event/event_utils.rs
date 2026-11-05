use java::lang::reflect::InvocationHandler;
use java::lang::reflect::Method;
use java::lang::reflect::Proxy;
use java::util::Arrays;
use java::util::HashSet;
use java::util::Set;
use crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils;

/// Provides some useful event-based utility methods.
/// @since 3.0
pub struct EventUtils;

impl EventUtils {
	/// Adds an event listener to the specified source.  This looks for an "add" method corresponding to the event
	/// type (addActionListener, for example).
	/// @param eventSource   the event source.
	/// @param listenerType  the event listener type.
	/// @param listener      the listener.
	/// @param <L>           the event listener type.
	/// @throws IllegalArgumentException if the object doesn't support the listener type.
	pub fn add_event_listener<L>(event_source: &java::lang::Object, listener_type: &java::lang::Class, listener: L) /* thrown(java.lang.IllegalArgumentException) */ {
		let r0 = 'try0: {
			MethodUtils::invoke_method(event_source, "add" + listener_type.getSimpleName(), listener);
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<ReflectiveOperationException>(e) => {
				break 'try0 Err(IllegalArgumentException::new("Unable to add listener for class " + event_source.getClass().getName() + " and public add" + listener_type.getSimpleName() + " method which takes a parameter of type " + listener_type.getName() + "."));
			},
			Err(_) => (),
			Ok(_) => (),
		}
	}

	/// Binds an event listener to a specific method on a specific object.
	/// @param <L>          the event listener type.
	/// @param target       the target object.
	/// @param methodName   the name of the method to be called.
	/// @param eventSource  the object which is generating events (JButton, JList, etc.).
	/// @param listenerType the listener interface (ActionListener.class, SelectionListener.class, etc.).
	/// @param eventTypes   the event types (method names) from the listener interface (if none specified, all will be
	/// supported).
	pub fn bind_events_to_method<L>(target: &java::lang::Object, method_name: &java::lang::String, event_source: &java::lang::Object, listener_type: &java::lang::Class, event_types: &[java::lang::String]) /* thrown(java.lang.IllegalArgumentException) */ {
		/* final */ let listener: L = listener_type.cast(&Proxy::newProxyInstance(&target.getClass().getClassLoader(), &[listener_type], EventBindingInvocationHandler::new(target, method_name, event_types)));
		crate::org::apache::commons::lang3::event::event_utils::EventUtils::add_event_listener(event_source, listener_type, listener)?;
	}

	pub fn new() -> crate::org::apache::commons::lang3::event::event_utils::EventUtils {
		let mut self_ = EventUtils;
	// empty
		self_
	}
}

struct EventBindingInvocationHandler {
	target: java::lang::Object,
	method_name: java::lang::String,
	event_types: java::util::Set,
}

impl EventBindingInvocationHandler {
	fn new(target: &java::lang::Object, method_name: &java::lang::String, event_types: &[java::lang::String]) -> crate::org::apache::commons::lang3::event::event_utils::EventBindingInvocationHandler {
		let mut self_ = EventBindingInvocationHandler {
			target: null,
			method_name: null,
			event_types: null,
		};

		self_.target = target;
		self_.methodName = method_name;
		self_.eventTypes = HashSet::new(&Arrays::asList(event_types));
		self_
	}

	/// Checks whether a method for the passed in parameters can be found.
	/// @param method the listener method invoked.
	/// @return a flag whether the parameters could be matched.
	fn has_matching_parameters_method(&self, method: &java::lang::reflect::Method) -> bool {
		return MethodUtils::get_accessible_method(&self.target.getClass(), self.method_name, &method.getParameterTypes()) != null;
	}

	/// Handles a method invocation on the proxy object.
	/// @param proxy the proxy instance.
	/// @param method the method to be invoked.
	/// @param parameters the parameters for the method invocation.
	/// @return the result of the method call.
	/// @throws SecurityException if an underlying accessible object's method denies the request.
	/// @see SecurityManager#checkPermission
	/// @throws Throwable if an error occurs
	pub fn invoke(&self, proxy: &java::lang::Object, method: &java::lang::reflect::Method, parameters: &[java::lang::Object]) -> java::lang::Object {
		if self.event_types.isEmpty() || self.event_types.contains(&method.getName()) {
			if self.has_matching_parameters_method(method) {
				return MethodUtils::invoke_method(self.target, self.method_name, parameters);
			}
			return MethodUtils::invoke_method(self.target, self.method_name);
		}
		unimplemented!();
	}
}

impl java::lang::reflect::InvocationHandler for EventBindingInvocationHandler {}