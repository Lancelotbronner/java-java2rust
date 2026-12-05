use crate::com::github::javaparser::symbolsolver::utils::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::utils::pair::Pair;
use java::util::ArrayList;
use java::util::List;
use java::util::Optional;
// use javassist::CtClass;  // no such package in this run
// use javassist::bytecode::ClassFile;  // no such package in this run
// use javassist::bytecode::ConstPool;  // no such package in this run

pub struct JavassistModuleHelper;

impl JavassistModuleHelper {
	pub const MODULE_INFO_CLASS_NAME: String = "module-info";
}