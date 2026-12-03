package java2rust;

import java.util.Objects;
import java.util.List;

/// A Rust path assembled from validated, escaped identifier segments.
public record RustPath(String value) {
	public RustPath {
		Objects.requireNonNull(value);
		if (value.isBlank() || value.startsWith("::") || value.endsWith("::"))
			throw new IllegalArgumentException("Invalid Rust path: " + value);
	}

	public static RustPath root(String name) {
		return new RustPath(Java2Rust.escapeKeyword(name));
	}

	public static RustPath rooted(List<String> segments) {
		return new RustPath(String.join("::", segments.stream()
			.map(segment -> segment.equals("crate") ? segment : Java2Rust.escapeKeyword(segment))
			.toList()));
	}

	public RustPath child(String name) {
		return new RustPath(value + "::" + Java2Rust.escapeKeyword(name));
	}

	public RustPath childPath(RustPath path) {
		return new RustPath(value + "::" + path.value);
	}

	@Override
	public String toString() {
		return value;
	}
}
