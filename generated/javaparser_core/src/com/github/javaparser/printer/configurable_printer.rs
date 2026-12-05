use crate::com::github::javaparser::printer::*;
use crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration;

pub trait ConfigurablePrinter: Printer {
	fn set_configuration(&self, configuration: &PrinterConfiguration) -> Printer;

	fn get_configuration(&self) -> PrinterConfiguration;
}