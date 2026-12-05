use crate::com::github::javaparser::utils::*;
use crate::com::github::javaparser::parse_start::ParseStart::COMPILATION_UNIT;
use crate::com::github::javaparser::providers::Providers::provider;
use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use crate::com::github::javaparser::java_parser::JavaParser;
use crate::com::github::javaparser::parse_result::ParseResult;
use crate::com::github::javaparser::parser_configuration::ParserConfiguration;
use crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use java::io::IOException;
use java::nio::file::Path;
use java::nio::file::Paths;
use java::util::ArrayList;
use java::util::Collections;
use java::util::List;
use java::util::zip::ZipEntry;
use java::util::zip::ZipFile;

/// A collection of Java source files and its sub-directories located in a ZIP or JAR file on the file system.
/// Files can be parsed with a callback.
pub struct SourceZip {
	zip_path: Path,
	parser_configuration: ParserConfiguration,
}

impl SourceZip {
	pub fn new(zip_path: &Path) -> SourceZip {
		SourceZip::new(zip_path, ParserConfiguration::new())
	}

	pub fn new(zip_path: &Path, configuration: &ParserConfiguration) /* thrown(java.lang.AssertionError) */ -> SourceZip {
		let mut self_ = SourceZip {
			zip_path: null,
			parser_configuration: null,
		};

		Utils::assert_not_null(zip_path)?;
		Utils::assert_not_null(configuration)?;
		self_.zipPath = zip_path.normalize();
		self_.parserConfiguration = configuration;
		Log::info("New source zip at \"%s\"", || self_.zipPath);
		self_
	}

	/// Tries to parse all '.java' files in the ZIP located at this <i>SourceZip</i>'s path and returns the parse
	/// results in a list.
	/// @return A list of path-compilation unit pairs.
	/// @throws IOException If an error occurs while trying to parse the given source.
	pub fn parse(&self) -> List {
		Log::info("Parsing zip at \"%s\"", || self.zip_path);
		let results: List = ArrayList::new();
		self.parse(|path, result| results.add(Pair::new(path, result)));
		return results;
	}

	/// Tries to parse all '.java' files in the ZIP located at this <i>SourceZip</i>'s path and returns the parse
	/// results in a list.
	/// @return A list of path-compilation unit pairs.
	/// @throws IOException If an error occurs while trying to parse the given source.
	pub fn parse(&self, callback: &Callback) -> SourceZip {
		Log::info("Parsing zip at \"%s\"", || self.zip_path);
		let java_parser: JavaParser = JavaParser::new(self.parser_configuration);
		let r0 = 'try0: {
			{ let zipFile: ZipFile = ZipFile::new(&self.zip_path.toFile()); for entry in Collections::list(&zip_file.entries()) {
				if !entry.isDirectory() && entry.getName().endsWith(".java") {
					Log::info("Parsing zip entry \"%s\"", || entry.getName());
					/* final */ let result: ParseResult<CompilationUnit> = match java_parser.parse(COMPILATION_UNIT, &match crate::com::github::javaparser::providers::Providers::provider(&zip_file.getInputStream(entry)) {
						Err(e) => break 'try0 Err(e),
						Ok(s) => s,
					}) {
						Err(e) => break 'try0 Err(e),
						Ok(s) => s,
					};
					callback.process(&Paths::get(&entry.getName()), result);
				}
			} }
			break 'try0 Ok(());
		};
		match r0 {
			Err(_) => (),
			Ok(_) => (),
		}
		return self;
	}

	/// Get the path of the ZIP file to be parsed.
	/// @return The absolute path of this ZIP file.
	pub fn get_zip_path(&self) -> Path {
		return self.zip_path;
	}

	pub fn get_parser_configuration(&self) -> ParserConfiguration {
		return self.parser_configuration;
	}

	pub fn set_parser_configuration(&mut self, parser_configuration: &ParserConfiguration) -> SourceZip {
		Utils::assert_not_null(parser_configuration)?;
		self.parserConfiguration = parser_configuration;
		return self;
	}
}

/// An interface to define a callback for each file that's parsed.
pub trait Callback {
	/// Process the given parse result.
	/// @param relativeZipEntryPath The relative path of the entry in the ZIP file that was parsed.
	/// @param result The parse result of file located at <i>absolutePath</i>.
	fn process(&self, relative_zip_entry_path: &Path, result: &ParseResult);
}