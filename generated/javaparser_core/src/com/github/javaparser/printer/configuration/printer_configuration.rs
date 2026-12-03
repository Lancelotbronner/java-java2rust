use java::util::Optional;
use java::util::Set;

/// This interface defines the API for printer configuration.
/// An option can be added or removed from the configuration. An indentation can also be added to it.
pub trait PrinterConfiguration {
	/*
	     * add or update an option
	     */
	fn add_option(&self, option: &crate::com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration;

	/*
	     * Remove an option
	     */
	fn remove_option(&self, option: &crate::com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration;

	/*
	     * True if an option is activated
	     */
	fn is_activated(&self, option: &crate::com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> bool;

	/*
	     * returns the specified option
	     */
	fn get(&self, option: &crate::com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> java::util::Optional;

	/*
	     * returns all activated options
	     */
	fn get(&self) -> java::util::Set;
}