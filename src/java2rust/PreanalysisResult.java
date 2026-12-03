package java2rust;

import java.util.List;
import java.util.Collection;

/// Stable snapshot of the crate and declaration index produced by preanalysis.
public record PreanalysisResult(List<RustJar> crates, List<RustItem> items) {
	public PreanalysisResult {
		crates = List.copyOf(crates);
		items = List.copyOf(items);
	}

	public static PreanalysisResult snapshot(List<RustJar> crates, Collection<RustItem> items) {
		return new PreanalysisResult(crates, List.copyOf(items));
	}
}
