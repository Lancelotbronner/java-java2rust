use crate::com::github::javaparser::printer::Printer;
use crate::com::github::javaparser::printer::configuration::Indentation::IndentType;
use crate::com::github::javaparser::utils::LineSeparator;
use java::util::Arrays;
use java::util::HashSet;
use java::util::Optional;
use java::util::Set;

/// Configuration options for the {@link Printer}.
pub struct DefaultPrinterConfiguration {
	default_options: java::util::Set,
}

impl DefaultPrinterConfiguration {
	pub fn new() -> crate::com::github::javaparser::printer::configuration::default_printer_configuration::DefaultPrinterConfiguration {}

	// contains all available options
	/*
	     * add the specified option if it does not exist or replace the existing option
	     */
	pub fn add_option(&self, option: &crate::com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration {
		self.remove_option(option);
		self.default_options.add(option);
		return self;
	}

	/*
	     * remove the specified option
	     */
	pub fn remove_option(&self, option: &crate::com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration {
		self.default_options.remove(option);
		return self;
	}

	/*
	     * True if an option is activated
	     */
	pub fn is_activated(&self, option: &crate::com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> bool {
		return self.default_options.contains(option);
	}

	/*
	     * returns the specified option
	     */
	pub fn get(&self, option: &crate::com::github::javaparser::printer::configuration::configuration_option::ConfigurationOption) -> java::util::Optional {
		return self.default_options.stream().filter(|o| o.equals(option)).findFirst();
	}

	/// returns all options configured
	pub fn get(&self) -> java::util::Set {
		return self.default_options;
	}
}

impl crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration for DefaultPrinterConfiguration {}

pub enum ConfigOption {
	OrderImports,
	SortImportsStrategy,
	PrintComments,
	PrintJavadoc,
	SpaceAroundOperators,
	ColumnAlignParameters,
	ColumnAlignFirstMethodChain,
	IndentCaseInSwitch,
	MaxEnumConstantsToAlignHorizontally,
	EndOfLineCharacter,
	Indentation,
	IndentPrintArraysOfAnnotations
}

impl ConfigOption {
	pub fn default_value(self) -> java::lang::Object {
		match self {
			ConfigOption::OrderImports => Boolean.class,
			ConfigOption::SortImportsStrategy => ImportOrderingStrategy.class,
			ConfigOption::PrintComments => Boolean.class,
			ConfigOption::PrintJavadoc => Boolean.class,
			ConfigOption::SpaceAroundOperators => Boolean.class,
			ConfigOption::ColumnAlignParameters => Boolean.class,
			ConfigOption::ColumnAlignFirstMethodChain => Boolean.class,
			ConfigOption::IndentCaseInSwitch => Boolean.class,
			ConfigOption::MaxEnumConstantsToAlignHorizontally => Integer.class,
			ConfigOption::EndOfLineCharacter => String.class,
			ConfigOption::Indentation => Indentation.class,
			ConfigOption::IndentPrintArraysOfAnnotations => Boolean.class,
		}
	}

	pub fn r#type(self) -> java::lang::Class {
		match self {
			ConfigOption::OrderImports => (),
			ConfigOption::SortImportsStrategy => (),
			ConfigOption::PrintComments => (),
			ConfigOption::PrintJavadoc => (),
			ConfigOption::SpaceAroundOperators => (),
			ConfigOption::ColumnAlignParameters => (),
			ConfigOption::ColumnAlignFirstMethodChain => (),
			ConfigOption::IndentCaseInSwitch => (),
			ConfigOption::MaxEnumConstantsToAlignHorizontally => Integer::valueOf(5),
			ConfigOption::EndOfLineCharacter => LineSeparator::SYSTEM.as_raw_string(),
			ConfigOption::Indentation => Indentation::new(IndentType::SPACES, 4),
			ConfigOption::IndentPrintArraysOfAnnotations => (),
		}
	}
}