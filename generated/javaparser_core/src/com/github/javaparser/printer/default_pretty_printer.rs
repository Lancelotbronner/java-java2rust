use crate::com::github::javaparser::printer::*;
use java::lang::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor;
use crate::com::github::javaparser::printer::configuration::default_printer_configuration::DefaultPrinterConfiguration;
use crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration;
use java::util::function::Function;

/// Pretty printer for AST nodes.
pub struct DefaultPrettyPrinter {
	configuration: PrinterConfiguration,
	visitor_factory: Function,
}

impl DefaultPrettyPrinter {
	// static methods
	fn create_default_visitor() -> Function {
		return |config| DefaultPrettyPrinterVisitor::new(config, SourcePrinter::new(config));
	}

	fn create_default_configuration() -> PrinterConfiguration {
		return DefaultPrinterConfiguration::new();
	}

	pub fn new() -> DefaultPrettyPrinter {
		DefaultPrettyPrinter::new(&DefaultPrettyPrinter::create_default_configuration())
	}

	pub fn new(configuration: &PrinterConfiguration) -> DefaultPrettyPrinter {
		DefaultPrettyPrinter::new(&DefaultPrettyPrinter::create_default_visitor(), configuration)
	}

	pub fn new(visitor_factory: &Function, configuration: &PrinterConfiguration) -> DefaultPrettyPrinter {
		let mut self_ = DefaultPrettyPrinter {
			configuration: null,
			visitor_factory: null,
		};

		self_.configuration = configuration;
		self_.visitorFactory = visitor_factory;
		self_
	}

	// Constructors
	// Methods
	/*
	     * Returns the Printer configuration
	     */
	pub fn get_configuration(&self) -> PrinterConfiguration {
		return self.configuration;
	}

	/*
	     * set or update the PrettyPrinter configuration
	     */
	pub fn set_configuration(&mut self, configuration: &PrinterConfiguration) -> Printer {
		self.configuration = configuration;
		return self;
	}

	pub fn print(&self, node: &Node) -> String {
		// lazy initialization of visitor which can have a state (like a buffer)
		let visitor: VoidVisitor<Void> = self.visitor_factory.apply(self.configuration);
		node.accept(visitor, null);
		return visitor.toString();
	}
}

impl ConfigurablePrinter for DefaultPrettyPrinter {}

impl Printer for DefaultPrettyPrinter {}