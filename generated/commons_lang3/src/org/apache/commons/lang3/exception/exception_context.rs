use java::util::List;
use java::util::Set;
use crate::org::apache::commons::lang3::tuple::pair::Pair;

/// Allows the storage and retrieval of contextual information based on label-value
/// pairs for exceptions.
/// <p>
/// Implementations are expected to manage the pairs in a list-style collection
/// that keeps the pairs in the sequence of their addition.
/// </p>
/// @see ContextedException
/// @see ContextedRuntimeException
/// @since 3.0
pub trait ExceptionContext {
	/// Adds a contextual label-value pair into this context.
	/// <p>
	/// The pair will be added to the context, independently of an already
	/// existing pair with the same label.
	/// </p>
	/// @param label  the label of the item to add, {@code null} not recommended
	/// @param value  the value of item to add, may be {@code null}
	/// @return {@code this}, for method chaining, not {@code null}
	fn add_context_value(&self, label: &java::lang::String, value: &java::lang::Object) -> crate::org::apache::commons::lang3::exception::exception_context::ExceptionContext;

	/// Gets the full list of label-value pairs defined in the contextual data.
	/// @return the list of pairs, not {@code null}
	fn get_context_entries(&self) -> java::util::List;

	/// Gets the full set of labels defined in the contextual data.
	/// @return the set of labels, not {@code null}
	fn get_context_labels(&self) -> java::util::Set;

	/// Gets all the contextual data values associated with the label.
	/// @param label  the label to get the contextual values for, may be {@code null}
	/// @return the contextual values associated with the label, never {@code null}
	fn get_context_values(&self, label: &java::lang::String) -> java::util::List;

	/// Gets the first available contextual data value associated with the label.
	/// @param label  the label to get the contextual value for, may be {@code null}
	/// @return the first contextual value associated with the label, may be {@code null}
	fn get_first_context_value(&self, label: &java::lang::String) -> java::lang::Object;

	/// Gets the contextualized error message based on a base message.
	/// This will add the context label-value pairs to the message.
	/// @param baseMessage  the base exception message <strong>without</strong> context information appended
	/// @return the exception message <strong>with</strong> context information appended, not {@code null}
	fn get_formatted_exception_message(&self, base_message: &java::lang::String) -> java::lang::String;

	/// Sets a contextual label-value pair into this context.
	/// <p>
	/// The pair will be added normally, but any existing label-value pair with
	/// the same label is removed from the context.
	/// </p>
	/// @param label  the label of the item to add, {@code null} not recommended
	/// @param value  the value of item to add, may be {@code null}
	/// @return {@code this}, for method chaining, not {@code null}
	fn set_context_value(&self, label: &java::lang::String, value: &java::lang::Object) -> crate::org::apache::commons::lang3::exception::exception_context::ExceptionContext;
}