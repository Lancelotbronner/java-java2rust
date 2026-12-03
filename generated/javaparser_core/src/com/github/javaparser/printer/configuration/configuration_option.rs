pub trait ConfigurationOption {
	/*
	     * Set a currentValue to an option
	     */
	fn value(&self, value: &java::lang::Object) -> crate::com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption;

	/*
	     * returns True if the option has a currentValue
	     */
	fn has_value(&self) -> bool;

	/*
	     * returns the currentValue as an Integer
	     */
	fn as_integer(&self) -> java::lang::Integer;

	/*
	     * returns the currentValue as a String
	     */
	fn as_string(&self) -> java::lang::String;

	/*
	     * returns the currentValue as a Boolean
	     */
	fn as_boolean(&self) -> java::lang::Boolean;

	fn as_value<T: java::lang::Object>(&self) -> T;
}