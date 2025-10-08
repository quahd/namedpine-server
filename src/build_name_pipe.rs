#![allow(non_snake_case)]

use core::panic;
use std::u32::MAX;
use windows::Win32::System::Pipes::{CreateNamedPipeW,NAMED_PIPE_MODE,PIPE_UNLIMITED_INSTANCES, ConnectNamedPipe};
use windows::core::{Result, Error};
use crate::convert2utf16;
use std::os::windows::io::{OwnedHandle, FromRawHandle, AsRawHandle, RawHandle};

use windows::{
    core::*, Win32::{Foundation::*,Storage::FileSystem::{PIPE_ACCESS_DUPLEX,ReadFile, WriteFile}},
};
use std::thread;
use std::time::Duration;

pub fn build() -> std::result::Result<OwnedHandle, Error>  {
    //std::ptr::null_mut();
    let str = "\\\\.\\pipe\\mynamedpipe";
    let name = convert2utf16::convertutf8toutf16(str);
    let h_pipe = unsafe{ CreateNamedPipeW(
        PCWSTR(name.as_ptr()),
        PIPE_ACCESS_DUPLEX,
        NAMED_PIPE_MODE(4u32) | NAMED_PIPE_MODE(2u32) | NAMED_PIPE_MODE(0u32) ,
        PIPE_UNLIMITED_INSTANCES,
        MAX,
        MAX,
        0,
        None
    )};
    if h_pipe == INVALID_HANDLE_VALUE {
        Err(Error::from_thread())
    } else {
        let raw = h_pipe.0 as RawHandle;
        let owned = unsafe {OwnedHandle::from_raw_handle(raw)};
        Ok(owned)
    }
}



pub fn connect(h_pipe: &OwnedHandle) {
    if let Err(_err) = unsafe {ConnectNamedPipe(HANDLE(h_pipe.as_raw_handle()), None)} {
        println!("connect error: {:?}", _err);
        return;
    }
}
pub fn read_pipe(h_pipe: &OwnedHandle){
    // let mut lpnumberofbytesread = 0u32;
    // let mut lpbuffer  = vec![0u8; 512];
    loop{
        let mut mess = String::new();
        let mut main_buffer_read:Vec<u8> = vec![];
        loop{
            let mut lpnumberofbytesread = 0u32;
            let mut lpbuffer  = vec![0u8; 512];
            thread::sleep(Duration::from_secs(1));
            match unsafe { 
                ReadFile(
                    HANDLE(h_pipe.as_raw_handle()), 
                    Some(& mut lpbuffer), 
                    Some( & mut lpnumberofbytesread), 
                    None,)
            } {
                Err(_err) => {
                    if _err.code() == HRESULT::from_win32(ERROR_MORE_DATA.0) || _err.code().0 as u32 == 2147942634 {
                        println!("vẫn còn data");
                        let _stt = lpbuffer[0];
                        let start = 1 ;
                        let end = lpnumberofbytesread as usize;
                        let mut lpbuffer_read: Vec<u8> = lpbuffer.to_vec();
                        let mut lpbuffer_read_clone = lpbuffer_read.clone();
                        main_buffer_read.append(&mut lpbuffer_read_clone);
                        let str2 = String::from_utf8_lossy(&lpbuffer_read).to_string();
                        if str2.is_empty() {
                            println!("chuỗi thành phần trống {}", &str2);
                            break;
                        }
                        mess.push_str(&str2);
                        println!("chuỗi thành phần  {}", &str2);
                    }
                    else{
                        println!("hết data");
                        if _err.code() == HRESULT::from_win32(ERROR_BROKEN_PIPE.0) || _err.code().0 as u32 == 2147942509{
                            eprintln!("thread_handle_new_conn - ReadFile err: {}", _err.message());
                            break;
                        }
                    }
                },
                Ok(()) => {
                    let _stt = lpbuffer[0];
                    let start = 1 ;
                    let end = lpnumberofbytesread as usize;
                    let  lpbuffer_read: Vec<u8> = lpbuffer.to_vec();
                    let mut lpbuffer_read_clone = lpbuffer_read.clone();
                    main_buffer_read.append(&mut lpbuffer_read_clone);
                    let str2 = String::from_utf8_lossy(&lpbuffer_read).to_string();
                    mess.push_str(&str2);
                    println!("[CLIENT] thành phần : {mess}");
                    break;
                }
            }
        // println!("{mess}");
        }
        if mess.is_empty() {
            let full_mess = String::from_utf8_lossy(&main_buffer_read).to_string();
            println!("[CLIENT] toàn phần  : {full_mess}");
            break;
        }
    }
}

pub fn write_pipe (h_pipe: &OwnedHandle) {
    let str2 = String::from("- Cách hiểu thứ nhất (đoạn ý): Đoạn văn được dùng với ý nghĩa để chỉ sự phân đoạn nội dung, phân đoạn ý của văn bản. Một văn bản bao gồm nhiều đoạn văn: Đoạn mở đầu văn bản, những đoạn khai triển văn bản, đoạn kết thúc văn bản. Mỗi đoạn phải có sự hoàn chỉnh nhất định nào đó về mặt ý, về mặt nội dung. Nhưng thế nào là một nội dung, một ý hoàn chỉnh thì không có tiêu chí để xác định rõ ràng. Một văn bản, tuỳ theo người đọc cảm nhận mà phân chia ra thành các đoạn, sự phân chia có thể không thống nhất giữa những người đọc: có người chia theo ý lớn, có người chia theo ý nhỏ. Ý lớn là đoạn bài có hai hoặc ba ý nhỏ được khai triển từ ý lớn, bao gồm hai hoặc ba đoạn văn ngắn, mỗi đoạn ngắn đó là một ý nhỏ, các đoạn này hợp ý với nhau thành một ý lớn; ý nhỏ là ý được khai triển từ ý lớn, về mặt nội dung chỉ triển khai theo một phương diện, một hướng cụ thể, mỗi ý nhỏ là một đoạn.Cách hiểu này khiến cho cách phân đoạn thiếu tính khách quan. Với cách hiểu này, diện mạo đoạn văn không được xác định (đoạn văn bắt đầu từ đâu, như thế nào, các câu văn trong đoạn có mối liên kết với nhau như thế nào,…) cho nên việc xây dựng đoạn văn trở nên khó khăn, phức tạp, khó rèn luyện các thao tác để trở thành kĩ năng kĩ xảo.- Cách hiểu thứ hai (đoạn lời): Đoạn văn được hiểu là sự phân chia văn bản thành những phần nhỏ, hoàn toàn dựa vào dấu hiệu hình thức: một đoạn văn bao gồm những câu văn nằm giữa hai dấu chấm xuống dòng.Cách hiểu này không tính tới tiêu chí nội dung, cơ sở ngữ nghĩa của đoạn văn. Với cách hiểu này, việc rèn luyện xây dựng đoạn văn càng trở nên mơ hồ, khó xác định vì đoạn văn không được xây dựng trên một cơ sở chung nào vì hình thức bao giờ cũng phải đi đôi với nội dung, bao chứa một nội dung nhất định và phù hợp với nội dung mà nó bao chứa.- Cách hiểu thứ ba (đoạn văn xét thao cả hai tiêu chí về ý và về lời): Đoạn văn vừa là kết quả của sự phân đoạn văn bản về nội dung ( dựa trên cơ sở logic ngữ nghĩa) vừa là kết quả của sự phân đoạn về hình thức ( dựa trên dấu hiệu hình thức thể hiện văn bản).");

    let mut numberofbytewritetten:u32 = 0;     
    let bufferWrite = str2.as_bytes(); // chuỗi sau chuyển đổi
    let  size_to_write:usize = bufferWrite.len();   // số byte gửi
    let mut start: usize =0 ; // bắt đầu
    let mut end:usize = start+512 ; // kết thúc lần 1
    let mut number_write: usize = size_to_write / 511;
    let phan_du: usize = size_to_write % 511;
    if phan_du !=0 {
        number_write += 1 ;
    }
    while number_write != 0 {

        let end2 = std::cmp::min(end, size_to_write); 
        end = end2;
        let mut vector_small = bufferWrite[start..end-1].to_vec();
        
        vector_small.insert(0, number_write as u8);

        start = end;
        end = start + 511;


        //let str = String::from_utf8_lossy(&vector_small);
        number_write -=1;
        if let Err(_err) = unsafe{ WriteFile(
            HANDLE(h_pipe.as_raw_handle()),
            Some(& vector_small),
            Some(&mut numberofbytewritetten),
            None
        )} {
            println!("lỗi ghi gile {:?}", _err);
            return;
        }
    };
    return;
}

