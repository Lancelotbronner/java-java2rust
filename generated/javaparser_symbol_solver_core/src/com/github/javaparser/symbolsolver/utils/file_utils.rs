use crate::com::github::javaparser::symbolsolver::utils::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::utils::utils::Utils;
use java::io::File;

pub struct FileUtils;

impl FileUtils {
	/*
	     * returns true if the filename exists otherwise return false
	     */
	pub fn is_valid_path(filename: &String) -> bool {
		let file: File = File::new(filename);
		return file.exists();
	}

	/*
	     * returns the parent path from the filename as string
	     */
	pub fn get_parent_path(filename: &String) -> String {
		Utils::assert_not_null(filename)?;
		let last_index: i32 = filename.lastIndexOf(File::separator);
		return filename.substring(0, last_index);
	}
}