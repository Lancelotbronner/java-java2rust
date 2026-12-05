use crate::com::github::javaparser::printer::*;
use java::lang::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor;
use crate::com::github::javaparser::printer::configuration::pretty_printer_configuration::PrettyPrinterConfiguration;
use crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration;
use java::util::function::Function;

/// Pretty printer for AST nodes.
/// This class is no longer acceptable to use because it is not sufficiently configurable and it is too tied to a specific implementation
/// <p> Use {@link Printer interface or DefaultPrettyPrinter default implementation } instead.
/// @deprecated This class could be removed in a future version. Use default DefaultPrettyPrinter.
pub struct PrettyPrinter {
	configuration: PrinterConfiguration,
	visitor_factory: Function,
}

impl PrettyPrinter {
	pub fn new() -> PrettyPrinter {
		PrettyPrinter::new(PrettyPrinterConfiguration::new())
	}

	pub fn new(configuration: &PrettyPrinterConfiguration) -> PrettyPrinter {
		PrettyPrinter::new(configuration, PrettyPrintVisitor::new)
	}

	pub fn new(configuration: &PrettyPrinterConfiguration, visitor_factory: &Function) -> PrettyPrinter {
		let mut self_ = PrettyPrinter {
			configuration: null,
			visitor_factory: null,
		};

		self_.configuration = configuration;
		self_.visitorFactory = visitor_factory;
		self_
	}

	/*
	     * Returns the PrettyPrinter configuration
	     */
	pub fn get_configuration(&self) -> PrinterConfiguration {
		return self.configuration;
	}

	/*
	     * set or update the PrettyPrinter configuration
	     */
	pub fn set_configuration(&mut self, configuration: &PrinterConfiguration) -> Printer {
		if !(java::lang::instance_of::<PrettyPrinterConfiguration>(configuration)) {
			return Err(IllegalArgumentException::new("PrettyPrinter must be configured with a PrettyPrinterConfiguration class"));
		}
		self.configuration = configuration;
		return self;
	}

	pub fn print(&self, node: &Node) -> String {
		/* final */ let visitor: VoidVisitor<Void> = self.visitor_factory.apply(self.configuration as PrettyPrinterConfiguration);
		node.accept(visitor, null);
		return visitor.toString();
	}
}

impl ConfigurablePrinter for PrettyPrinter {}

impl Printer for PrettyPrinter {}