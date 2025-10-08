#![allow(non_snake_case)]
use std::thread;
use std::os::windows::io::{OwnedHandle};
mod convert2utf16;
mod build_name_pipe;

unsafe extern "C" { fn write_pipe(h: *mut std::ffi::c_void); }

fn main() -> Result<(), windows::core::Error> {
    loop{
        let h_pipe: OwnedHandle =  build_name_pipe::build()?;
        build_name_pipe::connect(&h_pipe);
        thread::spawn( move ||  {
           build_name_pipe::write_pipe(&h_pipe);
           println!("done write");
           build_name_pipe::read_pipe(&h_pipe);
           println!("done read");
           println!("đóng 1 thread xử lý");
        });
    }

} 
