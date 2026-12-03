package java2rust;

import java.nio.file.Path;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.Map;

/// Immutable crate files prepared before any output is written.
public final class CrateOutputPlan {
	private final Map<Path, String> files;

	public CrateOutputPlan(Map<Path, String> files) {
		this.files = Collections.unmodifiableMap(new LinkedHashMap<>(files));
	}

	public Map<Path, String> files() {
		return files;
	}

	static final class Builder {
		private final Map<Path, String> files = new LinkedHashMap<>();

		void add(Path path, String contents) {
			Path normalized = path.normalize();
			if (normalized.isAbsolute() || normalized.startsWith(".."))
				throw new IllegalArgumentException("Output path escapes crate: " + path);
			if (files.putIfAbsent(normalized, contents) != null)
				throw new IllegalStateException("Output path collision: " + normalized);
		}

		CrateOutputPlan build() {
			return new CrateOutputPlan(files);
		}
	}
}
