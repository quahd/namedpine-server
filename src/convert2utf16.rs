pub fn convertutf8toutf16(str: &str) -> Vec<u16>{
    let mut v: Vec<u16> = str.encode_utf16().collect();
    v.push(0);
    v
}