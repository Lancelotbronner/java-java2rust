use crate::com::github::javaparser::utils::utils::Utils::assertNonEmpty;
use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::r#type::r#type::Type;
use crate::com::github::javaparser::metamodel::node_meta_model::NodeMetaModel;
use crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel;
use java::io::StringWriter;
use java::io::Writer;
use java::util::List;
use java::util::function::Predicate;
use javax::xml::stream::XMLOutputFactory;
use javax::xml::stream::XMLStreamException;
use javax::xml::stream::XMLStreamWriter;

/// Outputs an XML file containing the AST meant for inspecting it.
pub struct XmlPrinter {
	output_node_type: bool,
}

impl XmlPrinter {
	pub fn new(output_node_type: bool) -> crate::com::github::javaparser::printer::xml_printer::XmlPrinter {
		let mut self_ = XmlPrinter {
			output_node_type: false,
		};

		self_.outputNodeType = output_node_type;
		self_
	}

	/// Generate a xml string for given AST Node. Tag name of root element in the result document will be "root".
	/// @param node AST node to be converted to XML
	/// @return XML document corresponding to node
	pub fn output(&self, node: &crate::com::github::javaparser::ast::node::Node) -> java::lang::String {
		return self.string_writer_output(node, "root")?.toString();
	}

	/// Output XML data from an AST node to a String Builder. This method is kept for backward compatilibity only and
	/// should be removed in future releases.
	/// @param node AST node to be converted to XML
	/// @param name Tag name of root element in the resulting document
	/// @param level Nesting level of node in tree. Not used.
	/// @param builder Target object to receive the generated XML
	pub fn output(&self, node: &crate::com::github::javaparser::ast::node::Node, name: &java::lang::String, level: i32, builder: &java::lang::StringBuilder) /* thrown(com.github.javaparser.printer.RuntimeXMLStreamException) */ {
		builder.append(&self.string_writer_output(node, name)?.toString());
	}

	/// Create a string writer filled with XML document representing an AST node.
	/// <p>
	/// Returned stringWriter is not closed upon return because doing so {@link StringWriter#close() has no effect}.
	/// So users of this method are not required to close it.
	/// </p>
	/// @param node AST node to be converted to XML
	/// @param name Tag name of root element in the resulting document
	/// @return Stringwriter filled with XML document
	/// @throws RuntimeXMLStreamException Unchecked exception wrapping checked {@link XMLStreamException}, when any
	/// error on producing XML output occours
	pub fn string_writer_output(&self, node: &crate::com::github::javaparser::ast::node::Node, name: &java::lang::String) -> java::io::StringWriter {
		let string_writer: StringWriter = StringWriter::new();
		let r0 = 'try0: {
			self.output_document(node, name, string_writer);
			break 'try0 Ok(());
		};
		match r0 {
			Err(ex) if java::lang::instance_of::<XMLStreamException>(ex) => {
				break 'try0 Err(RuntimeXMLStreamException::new(ex));
			},
			Err(_) => (),
			Ok(_) => (),
		}
		return string_writer;
	}

	/// Output the XML Document representing given AST node to given writer.
	/// <p>
	/// This method creates a {@link XMLStreamWriter} that writes to given writer and delegates execution to
	/// {@link #outputDocument(Node, String, XMLStreamWriter)}
	/// </p>
	/// <p>
	/// Provided writer is NOT closed at the end of execution of this method.
	/// </p>
	/// @param node AST node to be converted to XML
	/// @param name Tag name of root element of document
	/// @param writer Target to get the document writen to
	/// @throws XMLStreamException When any error on outputting XML occours
	pub fn output_document(&self, node: &crate::com::github::javaparser::ast::node::Node, name: &java::lang::String, writer: &java::io::Writer) /* thrown(javax.xml.stream.XMLStreamException) */ {
		let output_factory: XMLOutputFactory = XMLOutputFactory::newInstance();
		let xml_writer: XMLStreamWriter = output_factory.createXMLStreamWriter(writer);
		let r0 = 'try0: {
			self.output_document(node, name, xml_writer);
			break 'try0 Ok(());
		};
		match r0 {
			Err(_) => (),
			Ok(_) => (),
		}
		xml_writer.close();

	}

	/// Output the XML Document representing an AST node to given XMLStreamWriter.
	/// <p>
	/// This method outputs the starting of XML document, then delegates to
	/// {@link #outputNode(Node, String, XMLStreamWriter) for writing the root element of XML document, and finally
	/// outputs the ending of XML document.
	/// </p>
	/// <p>
	/// This method is used when the root element of an XML document corresponds to an AST node. Would an element
	/// corresponding to an AST node be written as child of another element, then
	/// {@link #outputNode(String, Node, XMLStreamWriter)} should be used instead. Actually, outputNode is used
	/// recursively for outputting nested elements from AST.
	/// </p>
	/// <p>
	/// Provided xmlWriter is NOT closed at the end of execution of this method.
	/// </p>
	/// @param node AST node to be converted to XML
	/// @param name Tag name of root element of document
	/// @param xmlWriter Target to get document written to
	/// @throws XMLStreamException When any error on outputting XML occours
	/// @see outputNode(String, Node, XMLStreamWriter)
	pub fn output_document(&self, node: &crate::com::github::javaparser::ast::node::Node, name: &java::lang::String, xml_writer: &javax::xml::stream::XMLStreamWriter) /* thrown(javax.xml.stream.XMLStreamException) */ {
		xml_writer.writeStartDocument();
		self.output_node(node, name, xml_writer)?;
		xml_writer.writeEndDocument();
	}

	/// Output the XML Element representing an AST node to given writer.
	/// <p>
	/// This method outputs an XML Element with given tag name to writer. It is used recursively for generating nested
	/// elements corresponding to AST.
	/// </p>
	/// <p>
	/// For generating a complete XML document from an AST node, {@link outputDocument(String, Node, XMLStreamWriter)}
	/// should be used instead.
	/// </p>
	/// <p>
	/// Provided xmlWriter is NOT closed at the end of execution of this method.
	/// </p>
	/// @param node AST node to be converted to XML
	/// @param name Tag name of element corresponding to node
	/// @param xmlWriter Target to get XML written to
	/// @throws XMLStreamException When any error on outputting XML occours
	/// @see outputDocument(String, Node, XMLStreamWriter)
	pub fn output_node(&self, node: &crate::com::github::javaparser::ast::node::Node, name: &java::lang::String, xml_writer: &javax::xml::stream::XMLStreamWriter) /* thrown(java.lang.AssertionError | java.lang.NoSuchFieldError | java.lang.RuntimeException | javax.xml.stream.XMLStreamException) */ {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(node)?;
		crate::com::github::javaparser::utils::utils::Utils::assert_non_empty(name)?;
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(xml_writer)?;
		let meta_model: NodeMetaModel = node.get_meta_model();
		let all_property_meta_models: List = meta_model.get_all_property_meta_models();
		let non_null_node: Predicate = |property_meta_model| property_meta_model.get_value(node)? != null;
		let non_empty_list: Predicate = |property_meta_model| (property_meta_model.get_value(node)? as NodeList).is_non_empty();
		let type_list: Predicate = |property_meta_model| crate::com::github::javaparser::printer::xml_printer::TYPE_CLASS == property_meta_model.get_type();
		xml_writer.writeStartElement(name);
		// Output node type attribute
		if self.output_node_type {
			xml_writer.writeAttribute("nodeType", &meta_model.get_type_name());
		}
		let r0 = 'try0: {
			// Output attributes
			all_property_meta_models.stream().filter(PropertyMetaModel::isAttribute).filter(PropertyMetaModel::isSingular).forEach(|attribute_meta_model| {
				let r1 = 'try1: {
					/* final */ let attribute_name: String = attribute_meta_model.get_name();
					/* final */ let attribute_value: String = match attribute_meta_model.get_value(node) {
						Err(e) => break 'try1 Err(e),
						Ok(s) => s,
					}.toString();
					xml_writer.writeAttribute(attribute_name, attribute_value);
					break 'try1 Ok(());
				};
				match r1 {
					Err(ex) if java::lang::instance_of::<XMLStreamException>(ex) => {
						break 'try1 Err(RuntimeXMLStreamException::new(ex));
					},
					Err(_) => (),
					Ok(_) => (),
				}
			});
			// Output singular subNodes
			all_property_meta_models.stream().filter(PropertyMetaModel::isNode).filter(PropertyMetaModel::isSingular).filter(non_null_node).forEach(|sub_node_meta_model| {
				let r1 = 'try1: {
					/* final */ let sub_node: Node = match sub_node_meta_model.get_value(node) {
						Err(e) => break 'try1 Err(e),
						Ok(s) => s,
					} as Node;
					/* final */ let sub_node_name: String = sub_node_meta_model.get_name();
					if let Err(e) = self.output_node(sub_node, sub_node_name, xml_writer) {
						return Err(e);
					};
					break 'try1 Ok(());
				};
				match r1 {
					Err(ex) if java::lang::instance_of::<XMLStreamException>(ex) => {
						break 'try1 Err(RuntimeXMLStreamException::new(ex));
					},
					Err(_) => (),
					Ok(_) => (),
				}
			});
			// Output list subNodes
			all_property_meta_models.stream().filter(PropertyMetaModel::isNodeList).filter(non_null_node).filter(&non_empty_list.or(type_list)).forEach(|list_meta_model| {
				let r1 = 'try1: {
					let list_name: String = list_meta_model.get_name();
					let singular: String = list_name.substring(0, list_name.length() - 1);
					let node_list: NodeList<? extends Node> = match list_meta_model.get_value(node) {
						Err(e) => break 'try1 Err(e),
						Ok(s) => s,
					} as NodeList;
					xml_writer.writeStartElement(list_name);
					for sub_node in node_list {
						if let Err(e) = self.output_node(sub_node, singular, xml_writer) {
							return Err(e);
						};
					}
					xml_writer.writeEndElement();
					break 'try1 Ok(());
				};
				match r1 {
					Err(ex) if java::lang::instance_of::<XMLStreamException>(ex) => {
						break 'try1 Err(RuntimeXMLStreamException::new(ex));
					},
					Err(_) => (),
					Ok(_) => (),
				}
			});
			break 'try0 Ok(());
		};
		match r0 {
			Err(ex) if java::lang::instance_of::<RuntimeXMLStreamException>(ex) => {
				break 'try0 Err(ex.get_x_m_l_stream_cause());
			},
			Err(_) => (),
			Ok(_) => (),
		}
		xml_writer.writeEndElement();
	}

	pub fn print(node: &crate::com::github::javaparser::ast::node::Node) /* thrown(com.github.javaparser.printer.RuntimeXMLStreamException) */ {
		System::out.println(&XmlPrinter::new(true).output(node)?);
	}
}

static TYPE_CLASS: java::lang::Class = java::lang::class_of::<Type>();

/// RuntimeException subclass encapsulationg XMLStreamException.
/// <p>
/// Used for generating methods without checked exceptions, but allowing to selectively capture of XMLStreamException at
/// higher levels.
/// </p>
struct RuntimeXMLStreamException {
	base: java::lang::RuntimeException,
}

impl RuntimeXMLStreamException {
	pub fn new(cause: &javax::xml::stream::XMLStreamException) -> crate::com::github::javaparser::printer::xml_printer::RuntimeXMLStreamException {
		let mut self_ = RuntimeXMLStreamException {
			base: RuntimeException::new(cause),
		};
		self_
	}

	pub fn get_x_m_l_stream_cause(&self) -> javax::xml::stream::XMLStreamException {
		return self.base.getCause() as XMLStreamException;
	}
}

impl java::io::Serializable for RuntimeXMLStreamException {}