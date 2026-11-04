package java2rust;

import java.util.LinkedHashSet;
import java.util.Set;

/// Collects diagnostic messages during the pipeline and mirrors them to
/// stderr. Every message is recorded as a single line: javaparser's resolution
/// exceptions embed whole node dumps, which otherwise turn one diagnostic into
/// hundreds of lines. The collected lines are what {@link JavaTranspiler}
/// writes into {@link LOG_FILE} beside the generated sources.
public final class Diagnostics {
	/// Name of the file the collected diagnostics are written to.
	public static final String LOG_FILE = "stderr.log";

	/// Longest message kept verbatim; a longer one is cut here and marked with
	/// an ellipsis. The head of a diagnostic identifies the construct, the tail
	/// (usually a dumped node) does not.
	public static final int MESSAGE_LIMIT = 400;

	/// Every message produced by this run, deduplicated by its printed form,
	/// in first-seen order.
	private final Set<String> seen = new LinkedHashSet<>();

	/// Prints the message to stderr the first time this message is seen; later
	/// duplicates are recorded but not printed.
	public void error(final String message) {
		String printed = oneLine(message);
		if (seen.add(printed))
			System.err.println(printed);
	}

	/// Prints the message to stderr on every call (no deduplication); the printed
	/// line is stored once.
	public void errorEveryTime(final String message) {
		seen.add(oneLine(message));
		System.err.println(oneLine(message));
	}

	/// The collected diagnostics, one message per line.
	public String log() {
		StringBuilder sb = new StringBuilder();
		for (String message : seen)
			sb.append(message).append('\n');
		return sb.toString();
	}

	/// The printed form of a message: whitespace runs — including a dumped node's
	/// newlines — collapse to single spaces, and anything past {@link MESSAGE_LIMIT}
	/// is replaced by an ellipsis.
	private static String oneLine(final String message) {
		String line = message.strip().replaceAll("\\s+", " ");
		if (line.length() <= MESSAGE_LIMIT)
			return line;
		return line.substring(0, MESSAGE_LIMIT) + "…";
	}
}
