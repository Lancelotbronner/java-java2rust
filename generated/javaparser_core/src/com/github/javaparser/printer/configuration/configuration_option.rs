use crate::com::github::javaparser::printer::configuration::*;
use java::lang::*;

pub trait ConfigurationOption {
	/*
	     * Set a currentValue to an option
	     */
	fn value(&self, value: &Object) -> ConfigurationOption;

	/*
	     * returns True if the option has a currentValue
	     */
	fn has_value(&self) -> bool;

	/*
	     * returns the currentValue as an Integer
	     */
	fn as_integer(&self) -> Integer;

	/*
	     * returns the currentValue as a String
	     */
	fn as_string(&self) -> String;

	/*
	     * returns the currentValue as a Boolean
	     */
	fn as_boolean(&self) -> Boolean;

	fn as_value<T: Object>(&self) -> T;
}