use java::util::Optional;
use java::util::Set;

/// This interface defines the API for printer configuration.
/// An option can be added or removed from the configuration. An indentation can also be added to it.
pub trait PrinterConfiguration {
	/*
	     * add or update an option
	     */
	fn add_option(&self, option: &com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration;

	/*
	     * Remove an option
	     */
	fn remove_option(&self, option: &com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration;

	/*
	     * True if an option is activated
	     */
	fn is_activated(&self, option: &com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> bool;

	/*
	     * returns the specified option
	     */
	fn get(&self, option: &com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> /* Java */ java::util::Optional /**/;

	/*
	     * returns all activated options
	     */
	fn get(&self) -> HashSet<com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption>;
}