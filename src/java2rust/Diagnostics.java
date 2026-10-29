package java2rust;

import java.util.LinkedHashSet;
import java.util.Set;

/// Collects diagnostic messages during the pipeline and mirrors them to
/// stderr, preserving the pre-existing per-site behavior.
public final class Diagnostics {
	private final Set<String> seen = new LinkedHashSet<>();

	/// Prints the message to stderr the first time this exact message is
	/// seen; later duplicates are recorded but not printed.
	public void error(final String message) {
		if (seen.add(message))
			System.err.println(message);
	}

	/// Prints the message to stderr on every call (no deduplication).
	public void errorEveryTime(final String message) {
		System.err.println(message);
	}
}
