import org.junit.jupiter.api.Test;

public class StreamTest {

	@Test
	public void canConvertStreamsToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					java.util.List<String> out() {
						return java.util.List.of("a", "b", "c")
							.stream()
							.filter(s -> s.length() > 0)
							.map(s -> s + "!")
							.collect(java.util.stream.Collectors.toList());
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn out(&self) -> Vec {
						return java.util.List::of("a", "b", "c").stream().filter(|s| s.length() > 0).map(|s| s + "!").collect(&java.util.stream.Collectors::toList());
					}
				}""");
	}

}
