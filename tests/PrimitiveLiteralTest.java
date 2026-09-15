import org.junit.jupiter.api.Test;

public class PrimitiveLiteralTest {

	@Test
	public void canConvertPrimitiveLiteralsToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					char c = 'a';
					byte b = (byte) 1;
					short s = (short) 1;
					long l = 123L;
					void m() {
						char cc = '\\n';
						long ll = 9_000_000_000L;
					}
				}
				""", """
				pub struct A {
					c: u16 = 'a',
					b: i8 = 1 as i8,
					s: i16 = 1 as i16,
					l: i64 = 123,
				}
				
				impl A {
					fn m(&self) {
						let cc: char = '\\n';
						let ll: i64 = 9_000_000_000;
					}
				}""");
	}

}
