use java::io::IOException;
use java::nio::file::Files;
use java::nio::file::Path;
use java::util::HashMap;
use java::util::Map;

pub struct Bundle {
	files: java::util::Map = HashMap::new(),
}

impl Bundle {
	pub fn new() -> crate::java2rust::bundle::Bundle {
		let mut self_ = Bundle {
			..
		};
		self_
	}

	pub fn add(&self, path: &java::nio::file::Path, contents: &java::lang::String) /* thrown(java.lang.IllegalArgumentException | java.lang.IllegalStateException) */ {
		let normalized: Path = path.normalize();
		if normalized.isAbsolute() || normalized.startsWith("..") {
			return Err(IllegalArgumentException::new("Output path escapes crate: " + path));
		}
		if self.files.putIfAbsent(normalized, contents) != null {
			return Err(IllegalStateException::new("Output path collision: " + normalized));
		}
	}

	pub fn write(&self, output: &java::nio::file::Path) /* thrown(java.io.IOException) */ {
		for file in self.files.entrySet() {
			let destination: Path = output.resolve(&file.getKey());
			Files::createDirectories(&destination.getParent());
			Files::writeString(destination, &file.getValue());
		}
	}
}