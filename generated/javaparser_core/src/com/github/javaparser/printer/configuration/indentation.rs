/// This class defines the characteristics of an indentation: the type (space, tabs..) and the size (How many characters must be used to indent the code).
pub struct Indentation {
	r#type: crate::com::github::javaparser::printer::configuration::indentation::IndentType,
	size: i32,
	formatted_indentation: java::lang::String,
}

impl Indentation {
	const DEFAULT_SIZE: i32 = 4;

	pub fn new(r#type: &crate::com::github::javaparser::printer::configuration::indentation::IndentType, size: i32) -> crate::com::github::javaparser::printer::configuration::indentation::Indentation {
		let mut self_ = Indentation {
			r#type: null,
			size: 0,
			formatted_indentation: "",
		};

		self_.type = r#type;
		self_.size = size;
		self_.format();
		self_
	}

	pub fn new(r#type: &crate::com::github::javaparser::printer::configuration::indentation::IndentType) -> crate::com::github::javaparser::printer::configuration::indentation::Indentation {
		let mut self_ = Indentation::new(r#type, crate::com::github::javaparser::printer::configuration::indentation::Indentation::DEFAULT_SIZE);
		self_
	}

	/*
	     * set the size of the indentation (how many spaces or tabs?)
	     */
	pub fn set_size(&mut self, size: i32) -> crate::com::github::javaparser::printer::configuration::indentation::Indentation {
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
	pub fn set_type(&mut self, r#type: &crate::com::github::javaparser::printer::configuration::indentation::IndentType) -> crate::com::github::javaparser::printer::configuration::indentation::Indentation {
		self.type = r#type;
		self.format();
		return self;
	}

	pub fn get_type(&self) -> crate::com::github::javaparser::printer::configuration::indentation::IndentType {
		return self.r#type;
	}

	/*
	     * returns the formatted string that represents the identification
	     */
	pub fn get_indent(&self) -> java::lang::String {
		return self.formatted_indentation;
	}

	// format the indentation string
	fn format(&mut self) {
		let indent_string: StringBuilder = StringBuilder::new();
		let indent_char: char = self.r#type.car;
		for i in 0..self.size {
			indent_string.append(indent_char);
		}
		self.formatted_indentation = indent_string.toString();
	}

	pub fn to_string(&self) -> java::lang::String {
		return self.r#type.name() + " size=" + self.size;
	}
}

pub enum IndentType {
	Spaces,
	Tabs,
	TabsWithSpaceAlign
}

impl IndentType {
	pub fn car(self) -> java::lang::Character {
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

	pub fn get_car(&self) -> java::lang::Character {
		return self.car;
	}

	pub fn get_width(&self) -> i32 {
		return self.width;
	}
}