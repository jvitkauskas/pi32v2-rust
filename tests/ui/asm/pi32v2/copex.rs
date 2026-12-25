//@ build-pass
//@ add-minicore
//@ needs-asm-support
//@ ignore-backends: gcc
//@ needs-llvm-components: pi32v2
//@ revisions: default_cpu r3 ac791n generic enabled disabled
//@ compile-flags: --target=pi32v2-unknown-none
//@[r3] compile-flags: -Ctarget-cpu=r3
//@[ac791n] compile-flags: -Ctarget-cpu=ac791n
//@[generic] compile-flags: -Ctarget-cpu=generic
//@[enabled] compile-flags: -Ctarget-cpu=generic -Ctarget-feature=+copex
//@[disabled] compile-flags: -Ctarget-cpu=ac791n -Ctarget-feature=-copex

#![feature(no_core, asm_experimental_arch)]
#![no_core]
#![crate_type = "lib"]

extern crate minicore;

#[cfg(all(any(default_cpu, r3, ac791n, enabled), not(target_feature = "copex")))]
minicore::compile_error!("expected COPEX");

#[cfg(all(any(generic, disabled), target_feature = "copex"))]
minicore::compile_error!("unexpected COPEX");

#[target_feature(enable = "copex")]
pub unsafe fn cordic(mut x: u32) -> u32 {
    unsafe {
        minicore::asm!("r1_r0 = copex(r1_r0) (24)", inout("r0") x, out("r1") _);
    }
    x
}
