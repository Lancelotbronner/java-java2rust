use crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration;

pub trait ConfigurablePrinter: crate::com::github::javaparser::printer::printer::Printer {
	fn set_configuration(&self, configuration: &crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration) -> crate::com::github::javaparser::printer::printer::Printer;

	fn get_configuration(&self) -> crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration;
}