import org.junit.jupiter.api.Test;

public class EnumMethodTest {

	@Test
	public void canConvertEnumWithMethodsToRust() {
		Java2Rust.assertConversion(
			"""
				public enum Color {
					RED, GREEN, BLUE;
					public String desc() { return "c"; }
					public static Color find(String s) { return RED; }
				}
				""", """
				pub enum Color {
					Red,
					Green,
					Blue
				}""");
	}

	@Test
	public void canConvertAbstractEnumImplementsToRust() {
		Java2Rust.assertConversion(
			"""
				public interface Shape {
					double area();
				}
				public enum S implements Shape {
					SQUARE;
					public abstract double side();
					public double area() { return 1.0; }
				}
				""", """
				pub trait Shape {
					fn area(&self) -> f64;
				}
				
				pub enum S {
					Square
				}""");
	}

	@Test
	public void canConvertEnumValuesValueOfToRust() {
		Java2Rust.assertConversion(
			"""
				public enum Color {
					RED;
					void list() {
						Color[] c = Color.values();
						Color r = Color.valueOf("RED");
					}
				}
				""", """
				pub enum Color {
					Red
				}""");
	}

}
