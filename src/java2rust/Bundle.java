package java2rust;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.Map;

public final class Bundle {
	public final Map<Path, String> files = new HashMap<>();

	public Bundle() {}

	public void add(Path path, String contents) {
		Path normalized = path.normalize();
		if (normalized.isAbsolute() || normalized.startsWith(".."))
			throw new IllegalArgumentException("Output path escapes crate: " + path);
		if (files.putIfAbsent(normalized, contents) != null)
			throw new IllegalStateException("Output path collision: " + normalized);
	}

	public void write(Path output) throws IOException {
		for (var file : files.entrySet()) {
			Path destination = output.resolve(file.getKey());
			Files.createDirectories(destination.getParent());
			Files.writeString(destination, file.getValue());
		}
	}
}
