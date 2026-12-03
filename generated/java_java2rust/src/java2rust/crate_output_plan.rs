use java::nio::file::Path;
use java::util::Collections;
use java::util::LinkedHashMap;
use java::util::Map;

/// /// Immutable crate files prepared before any output is written.
pub struct CrateOutputPlan {
	files: java::util::Map,
}

impl CrateOutputPlan {
	pub fn new(files: &java::util::Map) -> crate::java2rust::crate_output_plan::CrateOutputPlan {
		let mut self_ = CrateOutputPlan {
			files: null,
		};

		self_.files = Collections::unmodifiableMap(LinkedHashMap::new(files));
		self_
	}

	pub fn files(&self) -> java::util::Map {
		return self.files;
	}
}

struct Builder {
	files: java::util::Map,
}

impl Builder {
	fn add(&self, path: &java::nio::file::Path, contents: &java::lang::String) /* thrown(java.lang.IllegalArgumentException | java.lang.IllegalStateException) */ {
		let normalized: Path = path.normalize();
		if normalized.isAbsolute() || normalized.startsWith("..") {
			return Err(IllegalArgumentException::new("Output path escapes crate: " + path));
		}
		if self.files.putIfAbsent(normalized, contents) != null {
			return Err(IllegalStateException::new("Output path collision: " + normalized));
		}
	}

	fn build(&self) -> crate::java2rust::crate_output_plan::CrateOutputPlan {
		return CrateOutputPlan::new(self.files);
	}
}