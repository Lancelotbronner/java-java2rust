package java2rust;

import java.util.List;

/// Analysis products consumed by crate rendering.
public record AnalysisResult(PreanalysisResult preanalysis, List<FunctionInfo> functions) {
	public AnalysisResult {
		functions = List.copyOf(functions);
	}
}
