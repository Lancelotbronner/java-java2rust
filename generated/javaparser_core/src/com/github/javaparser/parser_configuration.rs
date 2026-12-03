use crate::com::github::javaparser::parser_configuration::LanguageLevel::POPULAR;
use crate::com::github::javaparser::unicode_escape_processing_provider::PositionMapping;
use crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter;
use crate::com::github::javaparser::ast::validator::validator::Validator;
use crate::com::github::javaparser::ast::validator::language_level_validations;
use crate::com::github::javaparser::ast::validator::postprocessors;
use crate::com::github::javaparser::printer::lexicalpreservation::default_lexical_preserving_printer::DefaultLexicalPreservingPrinter;
use crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_printer::LexicalPreservingPrinter;
use crate::com::github::javaparser::resolution::symbol_resolver::SymbolResolver;
use crate::com::github::javaparser::utils::line_separator::LineSeparator;
use java::nio::charset::Charset;
use java::util::ArrayList;
use java::util::Arrays;
use java::util::List;
use java::util::Optional;
use java::util::function::Supplier;

/// The configuration that is used by the parser.
/// Note that this can be changed even when reusing the same JavaParser instance.
/// It will pick up the changes.
pub struct ParserConfiguration {
	detect_original_line_separator: bool,
	store_tokens: bool,
	attribute_comments: bool,
	do_not_assign_comments_preceding_empty_lines: bool,
	ignore_annotations_when_attributing_comments: bool,
	lexical_preservation_enabled: bool,
	preprocess_unicode_escapes: bool,
	symbol_resolver: crate::com::github::javaparser::resolution::symbol_resolver::SymbolResolver,
	tab_size: i32,
	language_level: crate::com::github::javaparser::parser_configuration::LanguageLevel,
	character_encoding: java::nio::charset::Charset,
	processors: java::util::List,
}

impl ParserConfiguration {
	pub fn new() -> crate::com::github::javaparser::parser_configuration::ParserConfiguration {
		let mut self_ = ParserConfiguration {
			detect_original_line_separator: true,
			store_tokens: true,
			attribute_comments: true,
			do_not_assign_comments_preceding_empty_lines: true,
			ignore_annotations_when_attributing_comments: false,
			lexical_preservation_enabled: false,
			preprocess_unicode_escapes: false,
			symbol_resolver: null,
			tab_size: 1,
			language_level: crate::com::github::javaparser::parser_configuration::POPULAR,
			character_encoding: crate::com::github::javaparser::providers::UTF8,
			processors: null,
		};

		self_.processors.add(|| ParserConfiguration.UnicodeEscapeProcessor::new());
		self_.processors.add(|| ParserConfiguration.LineEndingProcessor::new());
		self_.processors.add(|| Anon::new());
		self_.processors.add(|| Anon_2::new());
		self_.processors.add(|| Anon_3::new());
		self_.processors.add(|| Anon_4::new());
		self_
	}

	pub fn is_attribute_comments(&self) -> bool {
		return self.attribute_comments;
	}

	/// Whether to run CommentsInserter, which will put the comments that were found in the source code into the comment
	/// and javadoc fields of the nodes it thinks they refer to.
	pub fn set_attribute_comments(&mut self, attribute_comments: bool) -> crate::com::github::javaparser::parser_configuration::ParserConfiguration {
		self.attributeComments = attribute_comments;
		return self;
	}

	pub fn is_do_not_assign_comments_preceding_empty_lines(&self) -> bool {
		return self.do_not_assign_comments_preceding_empty_lines;
	}

	pub fn set_do_not_assign_comments_preceding_empty_lines(&mut self, do_not_assign_comments_preceding_empty_lines: bool) -> crate::com::github::javaparser::parser_configuration::ParserConfiguration {
		self.doNotAssignCommentsPrecedingEmptyLines = do_not_assign_comments_preceding_empty_lines;
		return self;
	}

	pub fn is_ignore_annotations_when_attributing_comments(&self) -> bool {
		return self.ignore_annotations_when_attributing_comments;
	}

	pub fn set_ignore_annotations_when_attributing_comments(&mut self, ignore_annotations_when_attributing_comments: bool) -> crate::com::github::javaparser::parser_configuration::ParserConfiguration {
		self.ignoreAnnotationsWhenAttributingComments = ignore_annotations_when_attributing_comments;
		return self;
	}

	pub fn set_store_tokens(&mut self, store_tokens: bool) -> crate::com::github::javaparser::parser_configuration::ParserConfiguration {
		self.storeTokens = store_tokens;
		if !store_tokens {
			self.set_attribute_comments(false);
		}
		return self;
	}

	pub fn is_store_tokens(&self) -> bool {
		return self.store_tokens;
	}

	pub fn get_tab_size(&self) -> i32 {
		return self.tab_size;
	}

	/// When a TAB character is encountered during parsing, the column position will be increased by this value.
	/// By default it is 1.
	pub fn set_tab_size(&mut self, tab_size: i32) -> crate::com::github::javaparser::parser_configuration::ParserConfiguration {
		self.tabSize = tab_size;
		return self;
	}

	/// Disabled by default.
	/// When this is enabled, LexicalPreservingPrinter.print can be used to reproduce
	/// the original formatting of the file.
	pub fn set_lexical_preservation_enabled(&mut self, lexical_preservation_enabled: bool) -> crate::com::github::javaparser::parser_configuration::ParserConfiguration {
		self.lexicalPreservationEnabled = lexical_preservation_enabled;
		return self;
	}

	pub fn is_lexical_preservation_enabled(&self) -> bool {
		return self.lexical_preservation_enabled;
	}

	/// Retrieve the SymbolResolver to be used while parsing, if any.
	pub fn get_symbol_resolver(&self) -> java::util::Optional {
		return Optional::ofNullable(self.symbol_resolver);
	}

	/// Set the SymbolResolver to be injected while parsing.
	pub fn set_symbol_resolver(&mut self, symbol_resolver: &crate::com::github::javaparser::resolution::symbol_resolver::SymbolResolver) -> crate::com::github::javaparser::parser_configuration::ParserConfiguration {
		self.symbolResolver = symbol_resolver;
		return self;
	}

	pub fn get_processors(&self) -> java::util::List {
		return self.processors;
	}

	pub fn set_language_level(&mut self, language_level: &crate::com::github::javaparser::parser_configuration::LanguageLevel) -> crate::com::github::javaparser::parser_configuration::ParserConfiguration {
		self.languageLevel = language_level;
		return self;
	}

	pub fn get_language_level(&self) -> crate::com::github::javaparser::parser_configuration::LanguageLevel {
		return self.language_level;
	}

	/// When set to true, unicode escape handling is done by preprocessing the whole input,
	/// meaning that all unicode escapes are turned into unicode characters before parsing.
	/// That means the AST will never contain literal unicode escapes. However,
	/// positions in the AST will point to the original input, which is exactly the same as without this option.
	/// Without this option enabled, the unicode escapes will not be processed and are transfered intact to the AST.
	pub fn set_preprocess_unicode_escapes(&mut self, preprocess_unicode_escapes: bool) -> crate::com::github::javaparser::parser_configuration::ParserConfiguration {
		self.preprocessUnicodeEscapes = preprocess_unicode_escapes;
		return self;
	}

	pub fn is_preprocess_unicode_escapes(&self) -> bool {
		return self.preprocess_unicode_escapes;
	}

	pub fn set_detect_original_line_separator(&mut self, detect_original_line_separator: bool) -> crate::com::github::javaparser::parser_configuration::ParserConfiguration {
		self.detectOriginalLineSeparator = detect_original_line_separator;
		return self;
	}

	pub fn is_detect_original_line_separator(&self) -> bool {
		return self.detect_original_line_separator;
	}

	pub fn get_character_encoding(&self) -> java::nio::charset::Charset {
		return self.character_encoding;
	}

	/// The character encoding used for reading input from files and streams. By default UTF8 is used.
	pub fn set_character_encoding(&mut self, character_encoding: &java::nio::charset::Charset) -> crate::com::github::javaparser::parser_configuration::ParserConfiguration {
		self.characterEncoding = character_encoding;
		return self;
	}
}

pub enum LanguageLevel {
	Java10,
	Java11,
	Java12,
	Java13,
	Java14,
	Java5,
	Java6,
	Java7,
	Java8,
	Java9,
	Java10,
	Java10Preview,
	Java11,
	Java11Preview,
	Java12,
	Java12Preview,
	Java13,
	Java13Preview,
	Java14,
	Java14Preview,
	Java15,
	Java15Preview,
	Java16,
	Java16Preview,
	Java17,
	Java17Preview,
	Java18,
	Java19,
	Java20,
	Java21,
	Java22,
	Java23,
	Java24,
	Java25,
	Java26
}

impl LanguageLevel {
	pub fn validator(self) -> crate::com::github::javaparser::ast::validator::validator::Validator {
		match self {
			LanguageLevel::Java10 => Java1_0Validator::new(),
			LanguageLevel::Java11 => Java1_1Validator::new(),
			LanguageLevel::Java12 => Java1_2Validator::new(),
			LanguageLevel::Java13 => Java1_3Validator::new(),
			LanguageLevel::Java14 => Java1_4Validator::new(),
			LanguageLevel::Java5 => Java5Validator::new(),
			LanguageLevel::Java6 => Java6Validator::new(),
			LanguageLevel::Java7 => Java7Validator::new(),
			LanguageLevel::Java8 => Java8Validator::new(),
			LanguageLevel::Java9 => Java9Validator::new(),
			LanguageLevel::Java10 => Java10Validator::new(),
			LanguageLevel::Java10Preview => Java10PreviewValidator::new(),
			LanguageLevel::Java11 => Java11Validator::new(),
			LanguageLevel::Java11Preview => Java11PreviewValidator::new(),
			LanguageLevel::Java12 => Java12Validator::new(),
			LanguageLevel::Java12Preview => Java12PreviewValidator::new(),
			LanguageLevel::Java13 => Java13Validator::new(),
			LanguageLevel::Java13Preview => Java13PreviewValidator::new(),
			LanguageLevel::Java14 => Java14Validator::new(),
			LanguageLevel::Java14Preview => Java14PreviewValidator::new(),
			LanguageLevel::Java15 => Java15Validator::new(),
			LanguageLevel::Java15Preview => Java15PreviewValidator::new(),
			LanguageLevel::Java16 => Java16Validator::new(),
			LanguageLevel::Java16Preview => Java16PreviewValidator::new(),
			LanguageLevel::Java17 => Java17Validator::new(),
			LanguageLevel::Java17Preview => Java17PreviewValidator::new(),
			LanguageLevel::Java18 => Java18Validator::new(),
			LanguageLevel::Java19 => Java19Validator::new(),
			LanguageLevel::Java20 => Java20Validator::new(),
			LanguageLevel::Java21 => Java21Validator::new(),
			LanguageLevel::Java22 => Java22Validator::new(),
			LanguageLevel::Java23 => Java23Validator::new(),
			LanguageLevel::Java24 => Java24Validator::new(),
			LanguageLevel::Java25 => Java25Validator::new(),
			LanguageLevel::Java26 => Java26Validator::new(),
		}
	}

	pub fn post_processor(self) -> crate::com::github::javaparser::ast::validator::postprocessors::post_processors::PostProcessors {
		match self {
			LanguageLevel::Java10 => null,
			LanguageLevel::Java11 => null,
			LanguageLevel::Java12 => null,
			LanguageLevel::Java13 => null,
			LanguageLevel::Java14 => null,
			LanguageLevel::Java5 => null,
			LanguageLevel::Java6 => null,
			LanguageLevel::Java7 => null,
			LanguageLevel::Java8 => null,
			LanguageLevel::Java9 => null,
			LanguageLevel::Java10 => Java10PostProcessor::new(),
			LanguageLevel::Java10Preview => Java10PostProcessor::new(),
			LanguageLevel::Java11 => Java11PostProcessor::new(),
			LanguageLevel::Java11Preview => Java11PostProcessor::new(),
			LanguageLevel::Java12 => Java12PostProcessor::new(),
			LanguageLevel::Java12Preview => Java12PostProcessor::new(),
			LanguageLevel::Java13 => Java13PostProcessor::new(),
			LanguageLevel::Java13Preview => Java13PostProcessor::new(),
			LanguageLevel::Java14 => Java14PostProcessor::new(),
			LanguageLevel::Java14Preview => Java14PostProcessor::new(),
			LanguageLevel::Java15 => Java15PostProcessor::new(),
			LanguageLevel::Java15Preview => Java15PostProcessor::new(),
			LanguageLevel::Java16 => Java16PostProcessor::new(),
			LanguageLevel::Java16Preview => Java16PostProcessor::new(),
			LanguageLevel::Java17 => Java17PostProcessor::new(),
			LanguageLevel::Java17Preview => Java17PostProcessor::new(),
			LanguageLevel::Java18 => Java18PostProcessor::new(),
			LanguageLevel::Java19 => Java19PostProcessor::new(),
			LanguageLevel::Java20 => Java20PostProcessor::new(),
			LanguageLevel::Java21 => Java21PostProcessor::new(),
			LanguageLevel::Java22 => Java22PostProcessor::new(),
			LanguageLevel::Java23 => Java23PostProcessor::new(),
			LanguageLevel::Java24 => Java24PostProcessor::new(),
			LanguageLevel::Java25 => Java25PostProcessor::new(),
			LanguageLevel::Java26 => Java26PostProcessor::new(),
		}
	}

	pub fn is_yield_supported(&self) -> bool {
		return Arrays::stream(crate::com::github::javaparser::parser_configuration::yieldSupport).anyMatch(|level| level == self);
	}
}

struct UnicodeEscapeProcessor {
	base: crate::com::github::javaparser::processor::Processor,
	_unicode_decoder: crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider,
}

impl UnicodeEscapeProcessor {
	pub fn pre_process(&mut self, inner_provider: &crate::com::github::javaparser::provider::Provider) -> crate::com::github::javaparser::provider::Provider {
		if self.is_preprocess_unicode_escapes() {
			self._unicodeDecoder = UnicodeEscapeProcessingProvider::new(inner_provider);
			return self._unicodeDecoder;
		}
		return inner_provider;
	}

	pub fn post_process(&self, result: &crate::com::github::javaparser::parse_result::ParseResult, configuration: &crate::com::github::javaparser::parser_configuration::ParserConfiguration) /* thrown(java.lang.IllegalArgumentException) */ {
		if self.is_preprocess_unicode_escapes() {
			result.get_result().ifPresent(|root| {
				let mapping: PositionMapping = self._unicodeDecoder.get_position_mapping();
				if !mapping.is_empty() {
					root.walk(|node| node.get_range().ifPresent(|range| node.set_range(&mapping.transform(range))))?;
				}
			});
		}
	}
}

struct LineEndingProcessor {
	base: crate::com::github::javaparser::processor::Processor,
	_line_ending_processing_provider: crate::com::github::javaparser::line_ending_processing_provider::LineEndingProcessingProvider,
}

impl LineEndingProcessor {
	pub fn pre_process(&mut self, inner_provider: &crate::com::github::javaparser::provider::Provider) -> crate::com::github::javaparser::provider::Provider {
		if self.is_detect_original_line_separator() {
			self._lineEndingProcessingProvider = LineEndingProcessingProvider::new(inner_provider);
			return self._lineEndingProcessingProvider;
		}
		return inner_provider;
	}

	pub fn post_process(&self, result: &crate::com::github::javaparser::parse_result::ParseResult, configuration: &crate::com::github::javaparser::parser_configuration::ParserConfiguration) {
		if self.is_detect_original_line_separator() {
			result.get_result().ifPresent(|root_node| {
				let detected_line_separator: LineSeparator = self._lineEndingProcessingProvider.get_detected_line_ending();
				// Set the line ending on the root node
				root_node.set_data(crate::com::github::javaparser::ast::node::LINE_SEPARATOR_KEY, detected_line_separator);
			// // Set the line ending on all children of the root node -- FIXME: Should ignore """textblocks"""
			// rootNode.findAll(Node.class)
			// .forEach(node -> node.setData(Node.LINE_SEPARATOR_KEY, detectedLineSeparator));
			});
		}
	}
}

struct Anon;

impl Anon {
	pub fn post_process(&self, result: &crate::com::github::javaparser::parse_result::ParseResult, configuration: &crate::com::github::javaparser::parser_configuration::ParserConfiguration) /* thrown(java.lang.IllegalArgumentException) */ {
		if configuration.is_attribute_comments() {
			result.if_successful(|result_node| result.get_comments_collection().ifPresent(|comments| CommentsInserter::new(configuration).insert_comments(result_node, &comments.copy().get_comments())?));
		}
	}
}

struct Anon_2;

impl Anon_2 {
	pub fn post_process(&self, result: &crate::com::github::javaparser::parse_result::ParseResult, configuration: &crate::com::github::javaparser::parser_configuration::ParserConfiguration) {
		let language_level: LanguageLevel = self.get_language_level();
		if language_level != null {
			if language_level.postProcessor != null {
				language_level.postProcessor.post_process(result, configuration);
			}
			if language_level.validator != null {
				language_level.validator.accept(&result.get_result().get(), ProblemReporter::new(|new_problem| result.get_problems().add(new_problem)));
			}
		}
	}
}

struct Anon_3;

impl Anon_3 {
	pub fn post_process(&self, result: &crate::com::github::javaparser::parse_result::ParseResult, configuration: &crate::com::github::javaparser::parser_configuration::ParserConfiguration) {
		configuration.get_symbol_resolver().ifPresent(|symbol_resolver| result.if_successful(|result_node| {
			if java::lang::instance_of::<CompilationUnit>(result_node) {
				result_node.set_data(crate::com::github::javaparser::ast::node::SYMBOL_RESOLVER_KEY, symbol_resolver);
			}
		}));
	}
}

struct Anon_4;

impl Anon_4 {
	pub fn post_process(&self, result: &crate::com::github::javaparser::parse_result::ParseResult, configuration: &crate::com::github::javaparser::parser_configuration::ParserConfiguration) {
		if configuration.is_lexical_preservation_enabled() {
			result.if_successful(|result_node| {
				LexicalPreservingPrinter::setup(result_node);
				result_node.set_data(crate::com::github::javaparser::ast::node::PRINTER_KEY, DefaultLexicalPreservingPrinter::new());
			});
		}
	}
}