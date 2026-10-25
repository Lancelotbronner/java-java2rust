pub trait ConfigurationOption {
	/*
	     * Set a currentValue to an option
	     */
	fn value(&self, value: ()) -> com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption;

	/*
	     * returns True if the option has a currentValue
	     */
	fn has_value(&self) -> bool;

	/*
	     * returns the currentValue as an Integer
	     */
	fn as_integer(&self) -> i32;

	/*
	     * returns the currentValue as a String
	     */
	fn as_string(&self) -> String;

	/*
	     * returns the currentValue as a Boolean
	     */
	fn as_boolean(&self) -> bool;

	fn as_value<T: ()>(&self) -> T;
}