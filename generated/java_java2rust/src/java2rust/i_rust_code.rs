pub trait IRustCode {
	fn print(&self, printer: &java2rust::rust_printer::RustPrinter);
}