/// This class defines the characteristics of an indentation: the type (space, tabs..) and the size (How many characters must be used to indent the code).
pub struct Indentation {
	type_: IndentType,
	size: i32,
	formatted_indentation: String = "",
}

impl Indentation {
	static DEFAULT_SIZE: i32 = 4;

	pub fn new(type_: &IndentType, size: i32) -> com::github::javaparser::printer::configuration::indentation::Indentation {
		self.type = type_;
		self.size = size;
		self.format();
	}

	pub fn new(type_: &IndentType) -> com::github::javaparser::printer::configuration::indentation::Indentation {
		this(type_, self.DEFAULT_SIZE);
	}

	/*
	     * set the size of the indentation (how many spaces or tabs?)
	     */
	pub fn set_size(&mut self, size: i32) -> com::github::javaparser::printer::configuration::indentation::Indentation {
		self.size = size;
		self.format();
		return self;
	}

	pub fn get_size(&self) -> i32 {
		return self.size;
	}

	/*
	     * set the type of the indentation (spaces, tabs...)
	     */
	pub fn set_type(&mut self, type_: &IndentType) -> com::github::javaparser::printer::configuration::indentation::Indentation {
		self.type = type_;
		self.format();
		return self;
	}

	pub fn get_type(&self) -> IndentType {
		return self.type_;
	}

	/*
	     * returns the formatted string that represents the identification
	     */
	pub fn get_indent(&self) -> String {
		return self.formatted_indentation;
	}

	// format the indentation string
	fn format(&mut self) {
		let indent_string: StringBuilder = StringBuilder::new();
		let indent_char: char = self.type_.car;
		for i in 0..self.size {
			indent_string.append(indent_char);
		}
		self.formatted_indentation = indent_string.toString();
	}

	pub fn to_string(&self) -> String {
		return format!("{a0 = self.type_.name()} size={a1 = self.size}");
	}
}

pub enum IndentType {
	Spaces,
	Tabs,
	TabsWithSpaceAlign
}

impl IndentType {
	pub fn car(self) -> u16 {
		match self {
			IndentType::Spaces => ' ',
			IndentType::Tabs => '\t',
			IndentType::TabsWithSpaceAlign => '\t',
		}
	}

	pub fn width(self) -> i32 {
		match self {
			IndentType::Spaces => 1,
			IndentType::Tabs => 4,
			IndentType::TabsWithSpaceAlign => 4,
		}
	}

	pub fn get_car(&self) -> u16 {
		return self.car;
	}

	pub fn get_width(&self) -> i32 {
		return self.width;
	}
}