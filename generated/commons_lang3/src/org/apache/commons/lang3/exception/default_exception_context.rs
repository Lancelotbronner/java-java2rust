use crate::org::apache::commons::lang3::exception::*;
use java::lang::*;
use java::io::Serializable;
use java::util::ArrayList;
use java::util::List;
use java::util::Objects;
use java::util::Set;
use java::util::stream::Collectors;
use java::util::stream::Stream;
use crate::org::apache::commons::lang3::strings::Strings;
use crate::org::apache::commons::lang3::tuple::immutable_pair::ImmutablePair;
use crate::org::apache::commons::lang3::tuple::pair::Pair;

/// Default implementation of the context storing the label-value pairs for contexted exceptions.
/// <p>
/// This implementation is serializable, however this is dependent on the values that
/// are added also being serializable.
/// </p>
/// @see ContextedException
/// @see ContextedRuntimeException
/// @since 3.0
pub struct DefaultExceptionContext {
	context_values: List = ArrayList::new(),
}

impl DefaultExceptionContext {
	const serialVersionUID: i64 = 20110706;

	pub fn new() -> DefaultExceptionContext {
	// empty
		DefaultExceptionContext {
			..
		}
	}

	/// {@inheritDoc}
	pub fn add_context_value(&self, label: &String, value: &Object) -> DefaultExceptionContext {
		self.context_values.add(ImmutablePair::new(label, value));
		return self;
	}

	/// {@inheritDoc}
	pub fn get_context_entries(&self) -> List {
		return self.context_values;
	}

	/// {@inheritDoc}
	pub fn get_context_labels(&self) -> Set {
		return self.stream().map(Pair::getKey).collect(&Collectors::toSet());
	}

	/// {@inheritDoc}
	pub fn get_context_values(&self, label: &String) -> List {
		return self.stream().filter(|pair| crate::org::apache::commons::lang3::strings::CS.equals(label, &pair.get_key())).map(Pair::getValue).collect(&Collectors::toList());
	}

	/// {@inheritDoc}
	pub fn get_first_context_value(&self, label: &String) -> Object {
		return self.stream().filter(|pair| crate::org::apache::commons::lang3::strings::CS.equals(label, &pair.get_key())).findFirst().map(Pair::getValue).orElse(null);
	}

	/// Builds the message containing the contextual information.
	/// @param baseMessage  the base exception message <strong>without</strong> context information appended
	/// @return the exception message <strong>with</strong> context information appended, never null
	pub fn get_formatted_exception_message(&self, base_message: &String) -> String {
		/* final */ let buffer: StringBuilder = StringBuilder::new(256);
		if base_message != null {
			buffer.append(base_message);
		}
		if !self.context_values.isEmpty() {
			if buffer.length() > 0 {
				buffer.append('\n');
			}
			buffer.append("Exception Context:\n");
			let mut i: i32 = 0;
			for /* final */ pair in self.context_values {
				buffer.append("\t[");
				buffer.append({ i += 1; i });
				buffer.append(':');
				buffer.append(&pair.get_key());
				buffer.append("=");
				/* final */ let value: Object = pair.get_value();
				let r0 = 'try0: {
					buffer.append(&Objects::toString(value));
					break 'try0 Ok(());
				};
				match r0 {
					Err(e) if java::lang::instance_of::<Exception>(e) => {
						buffer.append("Exception thrown on toString(): ");
						buffer.append(&ExceptionUtils::get_stack_trace(e));
					},
					Err(_) => (),
					Ok(_) => (),
				}
				buffer.append("]\n");
			}
			buffer.append("---------------------------------");
		}
		return buffer.toString();
	}

	/// {@inheritDoc}
	pub fn set_context_value(&self, label: &String, value: &Object) -> DefaultExceptionContext {
		self.context_values.removeIf(|p| crate::org::apache::commons::lang3::strings::CS.equals(label, &p.get_key()));
		self.add_context_value(label, value);
		return self;
	}

	fn stream(&self) -> Stream {
		return self.context_values.stream();
	}
}

impl ExceptionContext for DefaultExceptionContext {}

impl Serializable for DefaultExceptionContext {}