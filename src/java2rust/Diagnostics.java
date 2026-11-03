package java2rust;

import java.util.LinkedHashSet;
import java.util.Set;

/// Collects diagnostic messages during the pipeline and mirrors them to
/// stderr, preserving the pre-existing per-site behavior. The collected set
/// is what {@link JavaTranspiler} writes into {@link LOG_FILE} beside the
/// generated sources.
public final class Diagnostics {
	/// Name of the file the collected diagnostics are written to.
	public static final String LOG_FILE = "stderr.log";

	/// Every message produced by this run, deduplicated, in first-seen order.
	private final Set<String> seen = new LinkedHashSet<>();

	/// Prints the message to stderr the first time this exact message is
	/// seen; later duplicates are recorded but not printed.
	public void error(final String message) {
		if (seen.add(message))
			System.err.println(message);
	}

	/// Prints the message to stderr on every call (no deduplication);
	/// duplicates are recorded once.
	public void errorEveryTime(final String message) {
		seen.add(message);
		System.err.println(message);
	}

	/// The collected diagnostics, one message per line.
	public String log() {
		StringBuilder sb = new StringBuilder();
		for (String message : seen)
			sb.append(message).append('\n');
		return sb.toString();
	}
}
