use crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption;
use crate::com::github::javaparser::utils::utils::Utils;

/*
 * An option is a pair of ConfigOption and a currentValue
 */
pub struct DefaultConfigurationOption {
	config_option: crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption,
	current_value: java::lang::Object,
}

impl DefaultConfigurationOption {
	pub fn new(config_option: &crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption) -> crate::com::github::javaparser::printer::configuration::default_configuration_option::DefaultConfigurationOption {
		let mut self_ = DefaultConfigurationOption::new(config_option, null);
		self_
	}

	pub fn new(config_option: &crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption, value: &java::lang::Object) /* thrown(java.lang.IllegalArgumentException) */ -> crate::com::github::javaparser::printer::configuration::default_configuration_option::DefaultConfigurationOption {
		let mut self_ = DefaultConfigurationOption {
			config_option: null,
			current_value: null,
		};

		self_.configOption = config_option;
		if value != null {
			self_.value(value)?;
		}
		self_
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if o == null || !(java::lang::instance_of::<DefaultConfigurationOption>(o)) {
			return false;
		}
		let other: DefaultConfigurationOption = o as DefaultConfigurationOption;
		return self.config_option.equals(other.configOption);
	}

	pub fn hash_code(&self) -> i32 {
		return self.config_option.hashCode();
	}

	/// Set a currentValue to an option
	pub fn value(&mut self, value: &java::lang::Object) -> crate::com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption {
		Utils::assert_not_null(value)?;
		self.currentValue = value;
		// verify the currentValue's type
		if !(self.config_option.type.isAssignableFrom(&value.getClass())) {
			return Err(IllegalArgumentException::new(&String::format("%s is not an instance of %s", value, &self.config_option.type.getName())));
		}
		return self;
	}

	/// returns True if the option has a currentValue
	pub fn has_value(&self) -> bool {
		return self.currentValue != null;
	}

	/// returns the currentValue as an Integer
	pub fn as_integer(&self) -> java::lang::Integer {
		return self.cast()?;
	}

	/// returns the currentValue as a String
	pub fn as_string(&self) -> java::lang::String {
		return self.cast()?;
	}

	/// returns the currentValue as a Boolean
	pub fn as_boolean(&self) -> java::lang::Boolean {
		return self.cast()?;
	}

	pub fn as_value<T: java::lang::Object>(&self) -> T {
		return self.cast()?;
	}

	fn cast<T: java::lang::Object>(&self) -> T {
		if !self.has_value() {
			return Err(IllegalArgumentException::new(&String::format("The option %s has no currentValue", &self.config_option.name())));
		}
		if self.config_option.type.isAssignableFrom(&self.current_value.getClass()) {
			return self.config_option.type.cast(self.current_value) as T;
		}
		return Err(IllegalArgumentException::new(&String::format("%s cannot be cast to %s", self.current_value, &self.config_option.type.getName())));
	}
}

impl crate::com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption for DefaultConfigurationOption {}