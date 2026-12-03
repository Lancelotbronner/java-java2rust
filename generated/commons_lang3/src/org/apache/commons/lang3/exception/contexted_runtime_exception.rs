use java::util::List;
use java::util::Set;
use crate::org::apache::commons::lang3::tuple::pair::Pair;

/// A runtime exception that provides an easy and safe way to add contextual information.
/// <p>
/// An exception trace itself is often insufficient to provide rapid diagnosis of the issue.
/// Frequently what is needed is a select few pieces of local contextual data.
/// Providing this data is tricky however, due to concerns over formatting and nulls.
/// </p><p>
/// The contexted exception approach allows the exception to be created together with a
/// list of context label-value pairs. This additional information is automatically included in
/// the message and printed stack trace.
/// </p><p>
/// A checked version of this exception is provided by ContextedException.
/// </p>
/// <p>
/// To use this class write code as follows:
/// </p>
/// <pre>
/// try {
/// ...
/// } catch (Exception e) {
/// throw new ContextedRuntimeException("Error posting account transaction", e)
/// .addContextValue("Account Number", accountNumber)
/// .addContextValue("Amount Posted", amountPosted)
/// .addContextValue("Previous Balance", previousBalance);
/// }
/// }
/// </pre>
/// <p>
/// or improve diagnose data at a higher level:
/// </p>
/// <pre>
/// try {
/// ...
/// } catch (ContextedRuntimeException e) {
/// throw e.setContextValue("Transaction Id", transactionId);
/// } catch (Exception e) {
/// if (e instanceof ExceptionContext) {
/// e.setContextValue("Transaction Id", transactionId);
/// }
/// throw e;
/// }
/// }
/// </pre>
/// <p>
/// The output in a printStacktrace() (which often is written to a log) would look something like the following:
/// </p>
/// <pre>
/// org.apache.commons.lang3.exception.ContextedRuntimeException: java.lang.Exception: Error posting account transaction
/// Exception Context:
/// [1:Account Number=null]
/// [2:Amount Posted=100.00]
/// [3:Previous Balance=-2.17]
/// [4:Transaction Id=94ef1d15-d443-46c4-822b-637f26244899]
/// ---------------------------------
/// at org.apache.commons.lang3.exception.ContextedRuntimeExceptionTest.testAddValue(ContextedExceptionTest.java:88)
/// ..... (rest of trace)
/// </pre>
/// @see ContextedException
/// @since 3.0
pub struct ContextedRuntimeException {
	base: java::lang::RuntimeException,
	exception_context: crate::org::apache::commons::lang3::exception::exception_context::ExceptionContext,
}

impl ContextedRuntimeException {
	const serialVersionUID: i64 = 20110706;

	pub fn new() -> crate::org::apache::commons::lang3::exception::contexted_runtime_exception::ContextedRuntimeException {
		let mut self_ = ContextedRuntimeException {
			base: java::lang::RuntimeException::new(),
			exception_context: null,
		};

		self_.exception_context = DefaultExceptionContext::new();
		self_
	}

	pub fn new(message: &java::lang::String) -> crate::org::apache::commons::lang3::exception::contexted_runtime_exception::ContextedRuntimeException {
		let mut self_ = ContextedRuntimeException {
			base: RuntimeException::new(message),
			exception_context: null,
		};

		self_.exception_context = DefaultExceptionContext::new();
		self_
	}

	pub fn new(message: &java::lang::String, cause: &java::lang::Throwable) -> crate::org::apache::commons::lang3::exception::contexted_runtime_exception::ContextedRuntimeException {
		let mut self_ = ContextedRuntimeException {
			base: RuntimeException::new(message, cause),
			exception_context: null,
		};

		self_.exception_context = DefaultExceptionContext::new();
		self_
	}

	pub fn new(message: &java::lang::String, cause: &java::lang::Throwable, context: &mut crate::org::apache::commons::lang3::exception::exception_context::ExceptionContext) -> crate::org::apache::commons::lang3::exception::contexted_runtime_exception::ContextedRuntimeException {
		let mut self_ = ContextedRuntimeException {
			base: RuntimeException::new(message, cause),
			exception_context: null,
		};

		if context == null {
			context = DefaultExceptionContext::new();
		}
		self_.exception_context = context;
		self_
	}

	pub fn new(cause: &java::lang::Throwable) -> crate::org::apache::commons::lang3::exception::contexted_runtime_exception::ContextedRuntimeException {
		let mut self_ = ContextedRuntimeException {
			base: RuntimeException::new(cause),
			exception_context: null,
		};

		self_.exception_context = DefaultExceptionContext::new();
		self_
	}

	/// Adds information helpful to a developer in diagnosing and correcting the problem.
	/// For the information to be meaningful, the value passed should have a reasonable
	/// toString() implementation.
	/// Different values can be added with the same label multiple times.
	/// <p>
	/// Note: This exception is only serializable if the object added is serializable.
	/// </p>
	/// @param label  a textual label associated with information, {@code null} not recommended
	/// @param value  information needed to understand exception, may be {@code null}
	/// @return {@code this}, for method chaining, not {@code null}
	pub fn add_context_value(&self, label: &java::lang::String, value: &java::lang::Object) -> crate::org::apache::commons::lang3::exception::contexted_runtime_exception::ContextedRuntimeException {
		self.exception_context.add_context_value(label, value);
		return self;
	}

	/// {@inheritDoc}
	pub fn get_context_entries(&self) -> java::util::List {
		return self.exceptionContext.get_context_entries();
	}

	/// {@inheritDoc}
	pub fn get_context_labels(&self) -> java::util::Set {
		return self.exception_context.get_context_labels();
	}

	/// {@inheritDoc}
	pub fn get_context_values(&self, label: &java::lang::String) -> java::util::List {
		return self.exceptionContext.get_context_values(label);
	}

	/// {@inheritDoc}
	pub fn get_first_context_value(&self, label: &java::lang::String) -> java::lang::Object {
		return self.exceptionContext.get_first_context_value(label);
	}

	/// {@inheritDoc}
	pub fn get_formatted_exception_message(&self, base_message: &java::lang::String) -> java::lang::String {
		return self.exception_context.get_formatted_exception_message(base_message);
	}

	/// Provides the message explaining the exception, including the contextual data.
	/// @see Throwable#getMessage()
	/// @return the message, never null
	pub fn get_message(&self) -> java::lang::String {
		return self.get_formatted_exception_message(&self.base.getMessage());
	}

	/// Provides the message explaining the exception without the contextual data.
	/// @see Throwable#getMessage()
	/// @return the message
	/// @since 3.0.1
	pub fn get_raw_message(&self) -> java::lang::String {
		return self.base.getMessage();
	}

	/// Sets information helpful to a developer in diagnosing and correcting the problem.
	/// For the information to be meaningful, the value passed should have a reasonable
	/// toString() implementation.
	/// Any existing values with the same labels are removed before the new one is added.
	/// <p>
	/// Note: This exception is only serializable if the object added as value is serializable.
	/// </p>
	/// @param label  a textual label associated with information, {@code null} not recommended
	/// @param value  information needed to understand exception, may be {@code null}
	/// @return {@code this}, for method chaining, not {@code null}
	pub fn set_context_value(&self, label: &java::lang::String, value: &java::lang::Object) -> crate::org::apache::commons::lang3::exception::contexted_runtime_exception::ContextedRuntimeException {
		self.exception_context.set_context_value(label, value);
		return self;
	}
}

impl crate::org::apache::commons::lang3::exception::exception_context::ExceptionContext for ContextedRuntimeException {}

impl java::io::Serializable for ContextedRuntimeException {}