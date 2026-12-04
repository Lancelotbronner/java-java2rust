use crate::com::github::javaparser::position::Position;
use crate::com::github::javaparser::printer::configuration;
use crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption;
use crate::com::github::javaparser::printer::configuration::indentation::IndentType;
use crate::com::github::javaparser::utils::utils::Utils;
use java::util::Deque;
use java::util::LinkedList;

/// A support class for code that outputs formatted source code.
pub struct SourcePrinter {
	end_of_line_character: java::lang::String,
	indentation: crate::com::github::javaparser::printer::configuration::indentation::Indentation,
	indents: java::util::Deque = LinkedList::new(),
	reindented_indents: java::util::Deque = LinkedList::new(),
	last_printed_indent: java::lang::String = "",
	buf: java::lang::StringBuilder = StringBuilder::new(),
	cursor: crate::com::github::javaparser::position::Position = Position::new(crate::com::github::javaparser::position::Position::FIRST_LINE, crate::com::github::javaparser::position::Position::FIRST_COLUMN - 1),
	indented: bool = false,
}

impl SourcePrinter {
	fn new() -> crate::com::github::javaparser::printer::source_printer::SourcePrinter {
		let mut self_ = SourcePrinter::new(DefaultPrinterConfiguration::new());
		self_
	}

	fn new(configuration: &crate::com::github::javaparser::printer::configuration::pretty_printer_configuration::PrettyPrinterConfiguration) -> crate::com::github::javaparser::printer::source_printer::SourcePrinter {
		let mut self_ = SourcePrinter::new(&configuration.get_indentation(), &configuration.get_end_of_line_character());
		self_
	}

	fn new(configuration: &crate::com::github::javaparser::printer::configuration::printer_configuration::PrinterConfiguration) -> crate::com::github::javaparser::printer::source_printer::SourcePrinter {
		let mut self_ = SourcePrinter::new(&configuration.get(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::Indentation)).get().as_value(), &configuration.get(DefaultConfigurationOption::new(crate::com::github::javaparser::printer::configuration::default_printer_configuration::ConfigOption::EndOfLineCharacter)).get().as_string());
		self_
	}

	fn new(indentation: &crate::com::github::javaparser::printer::configuration::indentation::Indentation, eol: &java::lang::String) -> crate::com::github::javaparser::printer::source_printer::SourcePrinter {
		let mut self_ = SourcePrinter {
			end_of_line_character: null,
			indentation: null,
			..
		};

		self_.indentation = indentation;
		self_.endOfLineCharacter = eol;
		self_.indents.push("");
		self_
	}

	/// Add the default indentation to the current indentation and push it on the indentation stack.
	/// Does not actually output anything.
	pub fn indent(&self) -> crate::com::github::javaparser::printer::source_printer::SourcePrinter {
		let current_indent: String = self.indents.peek();
		match self.indentation.get_type() {
			IndentType::Spaces => {
			},
			IndentType::TabsWithSpaceAlign => {
				self.indents.push(current_indent + self.indentation.get_indent());
			},
			IndentType::Tabs => {
				self.indents.push(self.indentation.get_indent() + current_indent);
			},
			_ => {
				return Err(AssertionError::new("Unhandled indent type"));
			}
		}
		return self;
	}

	/// Add to the current indentation until it is reaches "column" and push it on the indentation stack.
	/// Does not actually output anything.
	pub fn indent_with_align_to(&self, column: i32) -> crate::com::github::javaparser::printer::source_printer::SourcePrinter {
		self.indents.push(&self.calculate_indent_with_align_to(column)?);
		return self;
	}

	fn calculate_indent_with_align_to(&self, column: i32) -> java::lang::String {
		if column < self.last_printed_indent.length() {
			return Err(IllegalStateException::new("Attempt to indent less than the previous indent."));
		}
		let new_indent: StringBuilder = StringBuilder::new(self.last_printed_indent);
		match self.indentation.get_type() {
			IndentType::Spaces => {
			},
			IndentType::TabsWithSpaceAlign => {
				while new_indent.length() < column {
					new_indent.append(&crate::com::github::javaparser::printer::configuration::indentation::IndentType::Spaces.get_car());
				}
			},
			IndentType::Tabs => {
				let current_indent_type: IndentType = self.indentation.get_type();
				let mut logical_indent_length: i32 = new_indent.length();
				while (logical_indent_length + current_indent_type.get_width()) <= column {
					new_indent.insert(0, &current_indent_type.get_car());
					logical_indent_length += current_indent_type.get_width();
				}
				while logical_indent_length < column {
					new_indent.append(&crate::com::github::javaparser::printer::configuration::indentation::IndentType::Spaces.get_car());
					logical_indent_length += 1;
				}
				let full_tab: StringBuilder = StringBuilder::new();
				for i in 0..current_indent_type.get_width() {
					full_tab.append(&crate::com::github::javaparser::printer::configuration::indentation::IndentType::Spaces.get_car());
				}
				let full_tab_string: String = full_tab.toString();
				if (new_indent.length() >= current_indent_type.get_width()) && new_indent.substring(new_indent.length() - current_indent_type.get_width()).equals(full_tab_string) {
					let i: i32 = new_indent.indexOf(full_tab_string);
					new_indent.replace(i, i + current_indent_type.get_width(), &current_indent_type.get_car().toString());
				}
			},
			_ => {
				return Err(AssertionError::new("Unhandled indent type"));
			}
		}
		return new_indent.toString();
	}

	/// Pop the last indentation of the indentation stack.
	/// Does not actually output anything.
	pub fn unindent(&self) -> crate::com::github::javaparser::printer::source_printer::SourcePrinter {
		if self.indents.isEmpty() {
			// the second time we over-unindent.
			return Err(IllegalStateException::new("Indent/unindent calls are not well-balanced."));
		}
		self.indents.pop();
		return self;
	}

	fn append(&mut self, arg: &java::lang::String) {
		self.buf.append(arg);
		self.cursor = self.cursor.with_column(self.cursor.column + arg.length());
	}

	/// Append the source string passed as argument to the buffer.
	/// If this is being appended at the beginning of a line, performs indentation first.
	/// <p>
	/// The source line to be printed should not contain newline/carriage-return characters;
	/// use {@link #println(String)} to automatically append a newline at the end of the source string.
	/// If the source line passed as argument contains newline/carriage-return characters would
	/// impredictably affect a correct computation of the current {@link #getCursor()} position.
	/// @param arg source line to be printed (should not contain newline/carriage-return characters)
	/// @return this instance, for nesting calls to method as fluent interface
	/// @see SourcePrinter#println(String)
	pub fn print(&mut self, arg: &java::lang::String) -> crate::com::github::javaparser::printer::source_printer::SourcePrinter {
		if !self.indented {
			self.last_printed_indent = self.indents.peek();
			self.append(self.last_printed_indent);
			self.indented = true;
		}
		self.append(arg);
		return self;
	}

	/// Append the source string passed as argument to the buffer, then append a newline.
	/// If this is being appended at the beginning of a line, performs indentation first.
	/// <p>
	/// The source line to be printed should not contain newline/carriage-return characters.
	/// If the source line passed as argument contains newline/carriage-return characters would
	/// impredictably affect a correct computation of the current {@link #getCursor()} position.
	/// @param arg source line to be printed (should not contain newline/carriage-return characters)
	/// @return this instance, for nesting calls to method as fluent interface
	pub fn println(&mut self, arg: &java::lang::String) -> crate::com::github::javaparser::printer::source_printer::SourcePrinter {
		self.print(arg);
		self.println();
		return self;
	}

	/// Append a newline to the buffer.
	/// @return this instance, for nesting calls to method as fluent interface
	pub fn println(&mut self) -> crate::com::github::javaparser::printer::source_printer::SourcePrinter {
		self.buf.append(self.end_of_line_character);
		// Start before the first column
		self.cursor = Position::new(self.cursor.line + 1, crate::com::github::javaparser::position::Position::FIRST_COLUMN - 1);
		self.indented = false;
		return self;
	}

	/// Return the current cursor position (line, column) in the source printer buffer.
	/// <p>
	/// Please notice in order to guarantee a correct computation of the cursor position,
	/// this printer expect the contracts of the methods {@link #print(String)} and {@link #println(String)}
	/// has been respected through all method calls, meaning the source string passed as argument to those method
	/// calls did not contain newline/carriage-return characters.
	/// @return the current cursor position (line, column).
	pub fn get_cursor(&self) -> crate::com::github::javaparser::position::Position {
		return self.cursor;
	}

	/// @return the currently printed source code.
	/// @deprecated use toString()
	pub fn get_source(&self) -> java::lang::String {
		return self.to_string();
	}

	/// @return the currently printed source code.
	pub fn to_string(&self) -> java::lang::String {
		return self.buf.toString();
	}

	/// Changes all EOL characters in "content" to the EOL character this SourcePrinter is using.
	pub fn normalize_eol_in_text_block(&self, content: &java::lang::String) -> java::lang::String {
		return Utils::normalize_eol_in_text_block(content, self.end_of_line_character);
	}

	/// Set the top-most indent to the column the cursor is currently in, can be undone with
	/// {@link #reindentToPreviousLevel()}. Does not actually output anything.
	pub fn reindent_with_align_to_cursor(&self) /* thrown(java.lang.AssertionError | java.lang.IllegalStateException) */ {
		let new_indent: String = self.calculate_indent_with_align_to(self.cursor.column)?;
		self.reindented_indents.push(&self.indents.pop());
		self.indents.push(new_indent);
	}

	/// Set the top-most indent to the column the cursor was before the last {@link #reindentWithAlignToCursor()} call.
	/// Does not actually output anything.
	pub fn reindent_to_previous_level(&self) /* thrown(java.lang.IllegalStateException) */ {
		if self.reindented_indents.isEmpty() {
			return Err(IllegalStateException::new("Reindent calls are not well-balanced."));
		}
		self.indents.pop();
		self.indents.push(&self.reindented_indents.pop());
	}

	/// Adds an indent to the top of the stack that is a copy of the current top indent.
	/// With this you announce "I'm going to indent the next line(s)" but not how far yet.
	/// Once you do know, you can pop this indent ("unindent") and indent to the right column.
	/// (Does not actually output anything.)
	pub fn duplicate_indent(&self) {
		self.indents.push(&self.indents.peek());
	}
}