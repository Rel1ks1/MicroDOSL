use crate::api;

#[unsafe(link_section=".user_builtins")]
static __UBS_0: [u8; 7] = [40,101,109,112,116,121,41];
#[unsafe(link_section=".user_builtins")]
static __UBS_1: [u8; 17] = [85,115,97,103,101,58,32,99,97,116,32,60,102,105,108,101,62];
#[unsafe(link_section=".user_builtins")]
static __UBS_2: [u8; 15] = [70,105,108,101,32,110,111,116,32,102,111,117,110,100,46];
#[unsafe(link_section=".user_builtins")]
static __UBS_3: [u8; 0] = [];
#[unsafe(link_section=".user_builtins")]
static __UBS_4: [u8; 26] = [85,115,97,103,101,58,32,119,114,105,116,101,32,60,102,105,108,101,62,32,60,116,101,120,116,62];
#[unsafe(link_section=".user_builtins")]
static __UBS_5: [u8; 2] = [111,107];
#[unsafe(link_section=".user_builtins")]
static __UBS_6: [u8; 12] = [119,114,105,116,101,32,102,97,105,108,101,100];
#[unsafe(link_section=".user_builtins")]
static __UBS_7: [u8; 16] = [85,115,97,103,101,58,32,114,109,32,60,102,105,108,101,62];
#[unsafe(link_section=".user_builtins")]
static __UBS_8: [u8; 7] = [100,101,108,101,116,101,100];
#[unsafe(link_section=".user_builtins")]
static __UBS_9: [u8; 14] = [102,105,108,101,32,110,111,116,32,102,111,117,110,100];
#[unsafe(link_section=".user_builtins")]
static __UBS_10: [u8; 19] = [85,115,97,103,101,58,32,116,111,117,99,104,32,60,102,105,108,101,62];
#[unsafe(link_section=".user_builtins")]
static __UBS_11: [u8; 11] = [111,107,32,40,101,120,105,115,116,115,41];
#[unsafe(link_section=".user_builtins")]
static __UBS_12: [u8; 2] = [111,107];
#[unsafe(link_section=".user_builtins")]
static __UBS_13: [u8; 12] = [116,111,117,99,104,32,102,97,105,108,101,100];
#[unsafe(link_section=".user_builtins")]
static __UBS_14: [u8; 18] = [85,115,97,103,101,58,32,115,116,97,116,32,60,102,105,108,101,62];
#[unsafe(link_section=".user_builtins")]
static __UBS_15: [u8; 14] = [102,105,108,101,32,110,111,116,32,102,111,117,110,100];
#[unsafe(link_section=".user_builtins")]
static __UBS_16: [u8; 53] = [77,105,99,114,111,68,79,83,76,32,97,112,112,115,47,99,111,109,109,97,110,100,115,32,40,117,115,101,114,109,111,100,101,44,32,118,105,97,32,105,110,116,32,48,120,56,48,32,65,80,73,41,58];
#[unsafe(link_section=".user_builtins")]
static __UBS_17: [u8; 41] = [32,32,104,101,108,112,32,108,115,32,99,97,116,32,119,114,105,116,101,32,116,111,117,99,104,32,114,109,32,115,116,97,116,32,100,102,32,101,99,104,111];
#[unsafe(link_section=".user_builtins")]
static __UBS_18: [u8; 41] = [32,32,99,97,108,99,32,116,105,109,101,32,117,112,116,105,109,101,32,119,104,111,97,109,105,32,112,119,100,32,97,98,111,117,116,32,117,110,97,109,101];
#[unsafe(link_section=".user_builtins")]
static __UBS_19: [u8; 48] = [32,32,97,112,105,32,115,121,115,99,97,108,108,32,114,105,110,103,115,32,108,115,112,99,105,32,99,112,117,105,110,102,111,32,104,119,105,110,102,111,32,103,112,117,105,110,102,111];
#[unsafe(link_section=".user_builtins")]
static __UBS_20: [u8; 38] = [32,32,105,110,105,116,99,116,108,32,116,97,114,32,114,101,98,111,111,116,32,115,104,117,116,100,111,119,110,32,117,115,101,114,109,111,100,101];
#[unsafe(link_section=".user_builtins")]
static __UBS_21: [u8; 24] = [85,115,97,103,101,58,32,99,97,108,99,32,60,97,62,32,60,111,112,62,32,60,98,62];
#[unsafe(link_section=".user_builtins")]
static __UBS_22: [u8; 14] = [73,110,118,97,108,105,100,32,110,117,109,98,101,114];
#[unsafe(link_section=".user_builtins")]
static __UBS_23: [u8; 5] = [69,114,114,111,114];
#[unsafe(link_section=".user_builtins")]
static __UBS_24: [u8; 19] = [114,111,111,116,32,40,117,115,101,114,109,111,100,101,32,97,112,112,41];
#[unsafe(link_section=".user_builtins")]
static __UBS_25: [u8; 3] = [65,58,47];
#[unsafe(link_section=".user_builtins")]
static __UBS_26: [u8; 16] = [77,105,99,114,111,68,79,83,76,32,118,48,46,52,46,48];
#[unsafe(link_section=".user_builtins")]
static __UBS_27: [u8; 60] = [65,108,108,32,116,101,114,109,105,110,97,108,32,99,111,109,109,97,110,100,115,32,114,117,110,32,97,115,32,117,115,101,114,109,111,100,101,32,97,112,112,115,32,118,105,97,32,105,110,116,32,48,120,56,48,32,65,80,73,46];
#[unsafe(link_section=".user_builtins")]
static __UBS_28: [u8; 42] = [77,105,99,114,111,68,79,83,76,32,48,46,52,46,48,32,105,54,56,54,32,98,97,114,101,45,109,101,116,97,108,32,40,117,115,101,114,109,111,100,101,41];
#[unsafe(link_section=".user_builtins")]
static __UBS_29: [u8; 77] = [83,121,115,99,97,108,108,115,58,32,84,73,77,69,44,76,73,83,84,44,82,69,65,68,44,83,89,83,73,78,70,79,44,84,73,67,75,83,44,69,88,73,84,44,80,85,84,83,44,87,82,73,84,69,44,68,69,76,44,83,84,65,84,44,68,70,44,75,69,82,78,69,76,95,67,77,68];
#[unsafe(link_section=".user_builtins")]
static __UBS_30: [u8; 51] = [112,102,95,116,101,115,116,58,32,114,101,97,100,105,110,103,32,115,117,112,101,114,118,105,115,111,114,45,111,110,108,121,32,112,97,103,101,32,102,114,111,109,32,114,105,110,103,51,46,46,46];
#[unsafe(link_section=".user_builtins")]
static __UBS_31: [u8; 23] = [112,102,95,116,101,115,116,58,32,69,82,82,79,82,32,110,111,32,102,97,117,108,116];
#[unsafe(link_section=".user_builtins")]
static __UBS_32: [u8; 77] = [65,108,114,101,97,100,121,32,114,117,110,110,105,110,103,32,97,115,32,117,115,101,114,109,111,100,101,32,97,112,112,46,32,40,107,101,114,110,101,108,32,100,101,109,111,58,32,116,121,112,101,32,39,117,115,101,114,109,111,100,101,39,32,97,116,32,98,111,111,116,32,115,104,101,108,108,41];
#[unsafe(link_section=".user_builtins")]
static __UBS_33: [u8; 29] = [85,110,107,110,111,119,110,32,99,111,109,109,97,110,100,46,32,84,121,112,101,32,39,104,101,108,112,39,46];

#[unsafe(link_section=".user_builtins")]
static __UB_B_BYTES: [u8; 6] = *b" bytes";
#[unsafe(link_section=".user_builtins")]
static __UB_B_UPTIME: [u8; 8] = *b"uptime: ";
#[unsafe(link_section=".user_builtins")]
static __UB_B_S: [u8; 1] = *b"s";

#[unsafe(link_section=".user_builtins")]
fn cmd_eq(cmd: &str, b: &[u8]) -> bool {
    cmd.as_bytes() == b
}
#[unsafe(link_section=".user_builtins")]
static __UBP_0: [u8; 6] = [115,105,122,101,58,32];
#[unsafe(link_section=".user_builtins")]
static __UBP_1: [u8; 15] = [102,105,114,115,116,32,99,108,117,115,116,101,114,58,32];
#[unsafe(link_section=".user_builtins")]
static __UBP_2: [u8; 12] = [117,115,101,100,32,98,121,116,101,115,58,32];
#[unsafe(link_section=".user_builtins")]
static __UBP_3: [u8; 13] = [116,111,116,97,108,32,98,121,116,101,115,58,32];
#[unsafe(link_section=".user_builtins")]
static __UBP_4: [u8; 12] = [102,114,101,101,32,98,121,116,101,115,58,32];
#[unsafe(link_section=".user_builtins")]
static __UBP_5: [u8; 2] = [61,32];
#[unsafe(link_section=".user_builtins")]
static __UBP_6: [u8; 13] = [65,80,73,32,118,101,114,115,105,111,110,58,32];
#[unsafe(link_section=".user_builtins")]
static __UBP_7: [u8; 17] = [83,89,83,95,71,69,84,95,84,73,67,75,83,32,45,62,32];
#[unsafe(link_section=".user_builtins")]
static __UBP_8: [u8; 17] = [83,89,83,95,83,89,83,73,78,70,79,32,32,32,45,62,32];
#[unsafe(link_section=".user_builtins")]
static mut CMD_BUF: [u8; 128] = [0; 128];
#[unsafe(link_section=".user_builtins")]
static mut CMD_LEN: usize = 0;

#[unsafe(link_section=".user_builtins")]
fn sys_call(id: u32, a1: u32, a2: u32, a3: u32) -> u32 {
    let ret: u32;
    unsafe {
        core::arch::asm!(
            "int 0x80",
            inout("eax") id => ret,
            in("ebx") a1,
            in("ecx") a2,
            in("edx") a3,
            options(nostack)
        );
    }
    ret
}

#[unsafe(link_section=".user_builtins")]
fn puts(s: &str) {
    sys_call(api::SYS_PUTS, s.as_ptr() as u32, s.len() as u32, 0);
}

#[unsafe(link_section=".user_builtins")]
fn put_u32(prefix: &str, v: u32) {
    let mut buf = [0u8; 80];
    let mut n = 0usize;
    let pb = prefix.as_bytes();
    let mut i=0usize; while i<pb.len() && n<buf.len(){buf[n]=pb[i]; n+=1; i+=1;}
    // dec
    let mut tmp=[0u8;10]; let mut t=0usize;
    if v==0 { tmp[0]=b'0'; t=1; }
    else { let mut x=v; while x>0 && t<10 { tmp[t]=(x%10) as u8 + b'0'; t+=1; x/=10; } }
    let mut j=t; while j>0 && n<buf.len(){ j-=1; buf[n]=tmp[j]; n+=1; }
    if let Ok(s)=core::str::from_utf8(&buf[..n]) { puts(s); }
}

#[unsafe(link_section=".user_builtins")]
fn get_ticks() -> u32 { sys_call(api::SYS_GET_TICKS, 0, 0, 0) }
#[unsafe(link_section=".user_builtins")]
fn get_time_packed() -> u32 { sys_call(api::SYS_GET_TIME, 0, 0, 0) }
#[unsafe(link_section=".user_builtins")]
fn sysinfo() -> u32 { sys_call(api::SYS_SYSINFO, 0, 0, 0) }

#[unsafe(link_section=".user_builtins")]
fn df() -> (u32,u32) {
    let mut out=[0u32;2];
    sys_call(api::SYS_DF, out.as_mut_ptr() as u32, 0, 0);
    (out[0], out[1])
}

#[unsafe(link_section=".user_builtins")]
fn list_files() {
    let mut buf = [0u8; 16*32];
    let count = sys_call(api::SYS_LIST_FILES, buf.as_mut_ptr() as u32, 32, 0) as usize;
    if count == 0 || count == u32::MAX as usize { puts(unsafe{core::str::from_utf8_unchecked(&__UBS_0)}); return; }
    let mut i=0usize;
    while i < count && i < 32 {
        let base = i*16;
        let mut line=[0u8;48];
        let mut n=0usize;
        line[n]=b' '; n+=1; line[n]=b' '; n+=1;
        // name
        let mut k=0usize; while k<8 && buf[base+k]!=b' ' && n<line.len(){ line[n]=buf[base+k]; n+=1; k+=1; }
        // ext
        let mut ext=false; let mut e=8usize; while e<11 { if buf[base+e]!=b' ' { ext=true; break; } e+=1; }
        if ext { if n<line.len(){line[n]=b'.'; n+=1;} e=8; while e<11 && buf[base+e]!=b' ' && n<line.len(){line[n]=buf[base+e]; n+=1; e+=1;} }
        while n < 20 { if n<line.len(){line[n]=b' '; n+=1;} else {break;} }
        let size = u32::from_le_bytes([buf[base+12],buf[base+13],buf[base+14],buf[base+15]]);
        // size
        let mut tmp=[0u8;10]; let mut t=0usize;
        if size==0 { tmp[0]=b'0'; t=1; } else { let mut x=size; while x>0 && t<10 { tmp[t]=(x%10) as u8 + b'0'; t+=1; x/=10; } }
        let mut j=t; while j>0 && n<line.len(){ j-=1; line[n]=tmp[j]; n+=1; }
        let suf=&__UB_B_BYTES; let mut z=0usize; while z<suf.len() && n<line.len(){line[n]=suf[z]; n+=1; z+=1;}
        if let Ok(s)=core::str::from_utf8(&line[..n]) { puts(s); }
        i+=1;
    }
}

#[unsafe(link_section=".user_builtins")]
fn read_file(name: &str) {
    if name.is_empty() { puts(unsafe{core::str::from_utf8_unchecked(&__UBS_1)}); return; }
    let mut out=[0u8;1024];
    let params=[out.as_mut_ptr() as u32, out.len() as u32];
    let r = sys_call(api::SYS_READ_FILE, name.as_ptr() as u32, name.len() as u32, params.as_ptr() as u32);
    if r == u32::MAX { puts(unsafe{core::str::from_utf8_unchecked(&__UBS_2)}); return; }
    let n = (r as usize).min(out.len());
    // print lines
    let mut start=0usize; let mut i=0usize;
    while i <= n {
        if i==n || out[i]==b'\n' || out[i]==b'\r' {
            if i>start {
                if let Ok(s)=core::str::from_utf8(&out[start..i]) { puts(s); }
            } else if i<n && out[i]==b'\n' {
                puts(unsafe{core::str::from_utf8_unchecked(&__UBS_3)});
            }
            start=i+1;
        }
        i+=1;
    }
}

#[unsafe(link_section=".user_builtins")]
fn write_file(args: &str) {
    let (name, text) = split_first(args);
    if name.is_empty() || text.is_empty() { puts(unsafe{core::str::from_utf8_unchecked(&__UBS_4)}); return; }
    let mut data=[0u8;512];
    let tb=text.as_bytes();
    let mut n=0usize; while n<tb.len() && n+1<data.len(){ data[n]=tb[n]; n+=1; }
    data[n]=b'\n'; n+=1;
    let params=[data.as_ptr() as u32, n as u32];
    let r = sys_call(api::SYS_WRITE_FILE, name.as_ptr() as u32, name.len() as u32, params.as_ptr() as u32);
    if r==0 { puts(unsafe{core::str::from_utf8_unchecked(&__UBS_5)}); } else { puts(unsafe{core::str::from_utf8_unchecked(&__UBS_6)}); }
}

#[unsafe(link_section=".user_builtins")]
fn rm_file(name: &str) {
    if name.is_empty() { puts(unsafe{core::str::from_utf8_unchecked(&__UBS_7)}); return; }
    let r = sys_call(api::SYS_DELETE_FILE, name.as_ptr() as u32, name.len() as u32, 0);
    if r==0 { puts(unsafe{core::str::from_utf8_unchecked(&__UBS_8)}); } else { puts(unsafe{core::str::from_utf8_unchecked(&__UBS_9)}); }
}

#[unsafe(link_section=".user_builtins")]
fn touch_file(name: &str) {
    if name.is_empty() { puts(unsafe{core::str::from_utf8_unchecked(&__UBS_10)}); return; }
    let mut st=[0u32;2];
    let r = sys_call(api::SYS_STAT_FILE, name.as_ptr() as u32, name.len() as u32, st.as_mut_ptr() as u32);
    if r==0 { puts(unsafe{core::str::from_utf8_unchecked(&__UBS_11)}); return; }
    let data: [u8;0] = [];
    let params=[data.as_ptr() as u32, 0u32];
    let r2 = sys_call(api::SYS_WRITE_FILE, name.as_ptr() as u32, name.len() as u32, params.as_ptr() as u32);
    if r2==0 { puts(unsafe{core::str::from_utf8_unchecked(&__UBS_12)}); } else { puts(unsafe{core::str::from_utf8_unchecked(&__UBS_13)}); }
}

#[unsafe(link_section=".user_builtins")]
fn stat_file(name: &str) {
    if name.is_empty() { puts(unsafe{core::str::from_utf8_unchecked(&__UBS_14)}); return; }
    let mut st=[0u32;2];
    let r = sys_call(api::SYS_STAT_FILE, name.as_ptr() as u32, name.len() as u32, st.as_mut_ptr() as u32);
    if r!=0 { puts(unsafe{core::str::from_utf8_unchecked(&__UBS_15)}); return; }
    put_u32(unsafe{core::str::from_utf8_unchecked(&__UBP_0)}, st[0]);
    put_u32(unsafe{core::str::from_utf8_unchecked(&__UBP_1)}, st[1]);
}

#[unsafe(link_section=".user_builtins")]
fn show_df() {
    let (used,total)=df();
    put_u32(unsafe{core::str::from_utf8_unchecked(&__UBP_2)}, used);
    put_u32(unsafe{core::str::from_utf8_unchecked(&__UBP_3)}, total);
    let free = total.saturating_sub(used);
    put_u32(unsafe{core::str::from_utf8_unchecked(&__UBP_4)}, free);
}

#[unsafe(link_section=".user_builtins")]
fn show_time() {
    let t = get_time_packed();
    let hh=((t>>16)&0xFF) as u8;
    let mm=((t>>8)&0xFF) as u8;
    let ss=(t&0xFF) as u8;
    let mut buf=[0u8;8];
    buf[0]=hh/10+b'0'; buf[1]=hh%10+b'0'; buf[2]=b':';
    buf[3]=mm/10+b'0'; buf[4]=mm%10+b'0'; buf[5]=b':';
    buf[6]=ss/10+b'0'; buf[7]=ss%10+b'0';
    if let Ok(s)=core::str::from_utf8(&buf){ puts(s); }
}

#[unsafe(link_section=".user_builtins")]
fn show_uptime() {
    let ticks = get_ticks();
    let secs = ticks/100;
    let hun = ticks%100;
    let mut line=[0u8;48];
    let p=&__UB_B_UPTIME; let mut n=0usize; while n<p.len(){line[n]=p[n]; n+=1;}
    // secs
    let mut tmp=[0u8;10]; let mut t=0usize; if secs==0{tmp[0]=b'0';t=1;} else { let mut x=secs; while x>0&&t<10{tmp[t]=(x%10) as u8+b'0'; t+=1; x/=10;} }
    let mut j=t; while j>0 && n<line.len(){j-=1; line[n]=tmp[j]; n+=1;}
    line[n]=b'.'; n+=1;
    line[n]=(hun/10) as u8 + b'0'; n+=1; line[n]=(hun%10) as u8 + b'0'; n+=1;
    let suf=&__UB_B_S; if n<line.len(){line[n]=suf[0]; n+=1;}
    if let Ok(s)=core::str::from_utf8(&line[..n]) { puts(s); }
}

#[unsafe(link_section=".user_builtins")]
fn show_help() {
    puts(unsafe{core::str::from_utf8_unchecked(&__UBS_16)});
    puts(unsafe{core::str::from_utf8_unchecked(&__UBS_17)});
    puts(unsafe{core::str::from_utf8_unchecked(&__UBS_18)});
    puts(unsafe{core::str::from_utf8_unchecked(&__UBS_19)});
    puts(unsafe{core::str::from_utf8_unchecked(&__UBS_20)});
}

#[unsafe(link_section=".user_builtins")]
fn show_calc(args: &str) {
    // simple a op b
    let mut parts = args.split_whitespace();
    let a = parts.next().unwrap_or_else(|| unsafe { core::str::from_utf8_unchecked(&[]) });
    let op = parts.next().unwrap_or_else(|| unsafe { core::str::from_utf8_unchecked(&[]) });
    let b = parts.next().unwrap_or_else(|| unsafe { core::str::from_utf8_unchecked(&[]) });
    if a.is_empty()||op.is_empty()||b.is_empty(){ puts(unsafe{core::str::from_utf8_unchecked(&__UBS_21)}); return; }
    let av=parse_i32(a); let bv=parse_i32(b);
    let (av,bv)=match (av,bv){ (Some(x),Some(y))=>(x,y), _=>{puts(unsafe{core::str::from_utf8_unchecked(&__UBS_22)}); return;} };
    let opb = op.as_bytes();
    let res = if opb == [b'+'] { Some(av+bv) }
        else if opb == [b'-'] { Some(av-bv) }
        else if opb == [b'*'] { Some(av*bv) }
        else if opb == [b'/'] { if bv!=0{Some(av/bv)} else {None} }
        else { None };
    match res { Some(v)=>put_u32(unsafe{core::str::from_utf8_unchecked(&__UBP_5)}, v as u32), None=>puts(unsafe{core::str::from_utf8_unchecked(&__UBS_23)}), }
}

#[unsafe(link_section=".user_builtins")]
fn parse_i32(s:&str)->Option<i32>{
    let bytes=s.as_bytes(); if bytes.is_empty(){return None;}
    let mut i=0usize; let mut neg=false;
    if bytes[0]==b'-'{neg=true; i=1;}
    if i>=bytes.len(){return None;}
    let mut v:i32=0;
    while i<bytes.len(){ let c=bytes[i]; if c<b'0'||c>b'9'{return None;} v = v*10 + (c-b'0') as i32; i+=1; }
    if neg { Some(-v) } else { Some(v) }
}

#[unsafe(link_section=".user_builtins")]
fn split_first(s: &str) -> (&str, &str) {
    let bytes=s.as_bytes();
    let mut i=0usize; while i<bytes.len() && bytes[i]==b' ' { i+=1; }
    let start=i;
    while i<bytes.len() && bytes[i]!=b' ' { i+=1; }
    let cmd=&s[start..i];
    while i<bytes.len() && bytes[i]==b' ' { i+=1; }
    let rest=&s[i..];
    (cmd,rest)
}

#[unsafe(link_section=".user_builtins")]
fn trim(s:&str)->&str{
    let b=s.as_bytes(); let mut start=0usize; let mut end=b.len();
    while start<end && (b[start]==b' '||b[start]==b'\n'||b[start]==b'\r'||b[start]==b'\t'){start+=1;}
    while end>start && (b[end-1]==b' '||b[end-1]==b'\n'||b[end-1]==b'\r'||b[end-1]==b'\t'){end-=1;}
    &s[start..end]
}

#[unsafe(link_section=".user_builtins")]
extern "C" fn user_app_entry() -> ! {
    unsafe {
        let len = core::ptr::read_volatile(&CMD_LEN);
        let mut tmp = [0u8; 128];
        let mut i=0usize; while i<len && i<128 { tmp[i]=CMD_BUF[i]; i+=1; }
        let cmdline = core::str::from_utf8(&tmp[..len]).unwrap_or_else(|_| core::str::from_utf8_unchecked(&[]));
        run_command(cmdline);
        core::arch::asm!("int 0x80", in("eax") api::SYS_EXIT, in("ebx") 0u32, options(nostack, noreturn));
    }
}

#[unsafe(link_section=".user_builtins")]
fn run_command(line: &str) {
    let line = trim(line);
    if line.is_empty() { return; }
    let (cmd, args) = split_first(line);
    let c = cmd.as_bytes();
    if c == [b'h',b'e',b'l',b'p'] { show_help(); }
    else if c == [b'l',b's'] || c == [b'd',b'i',b'r'] { list_files(); }
    else if c == [b'c',b'a',b't'] || c == [b't',b'y',b'p',b'e'] { read_file(trim(args)); }
    else if c == [b'w',b'r',b'i',b't',b'e'] { write_file(trim(args)); }
    else if c == [b't',b'o',b'u',b'c',b'h'] { touch_file(trim(args)); }
    else if c == [b'r',b'm'] || c == [b'd',b'e',b'l'] { rm_file(trim(args)); }
    else if c == [b's',b't',b'a',b't'] { stat_file(trim(args)); }
    else if c == [b'd',b'f'] { show_df(); }
    else if c == [b'e',b'c',b'h',b'o'] { puts(args); }
    else if c == [b'c',b'a',b'l',b'c'] { show_calc(trim(args)); }
    else if c == [b't',b'i',b'm',b'e'] { show_time(); }
    else if c == [b'u',b'p',b't',b'i',b'm',b'e'] { show_uptime(); }
    else if c == [b'w',b'h',b'o',b'a',b'm',b'i'] { puts(unsafe{core::str::from_utf8_unchecked(&__UBS_24)}); }
    else if c == [b'p',b'w',b'd'] { puts(unsafe{core::str::from_utf8_unchecked(&__UBS_25)}); }
    else if c == [b'a',b'b',b'o',b'u',b't'] { puts(unsafe{core::str::from_utf8_unchecked(&__UBS_26)}); puts(unsafe{core::str::from_utf8_unchecked(&__UBS_27)}); }
    else if c == [b'u',b'n',b'a',b'm',b'e'] { puts(unsafe{core::str::from_utf8_unchecked(&__UBS_28)}); }
    else if c == [b'a',b'p',b'i'] {
        put_u32(unsafe{core::str::from_utf8_unchecked(&__UBP_6)}, sysinfo());
        puts(unsafe{core::str::from_utf8_unchecked(&__UBS_29)});
    }
    else if c == [b's',b'y',b's',b'c',b'a',b'l',b'l'] {
        put_u32(unsafe{core::str::from_utf8_unchecked(&__UBP_7)}, get_ticks());
        put_u32(unsafe{core::str::from_utf8_unchecked(&__UBP_8)}, sysinfo());
        show_time();
    }
    else if c == [b'r',b'i',b'n',b'g',b's'] { sys_call(api::SYS_KERNEL_CMD, 108, 0, 0); }
    else if c == [b'p',b'f',b'_',b't',b'e',b's',b't'] {
        puts(unsafe{core::str::from_utf8_unchecked(&__UBS_30)});
        unsafe {
            // LFB is mapped supervisor-only; this must page-fault in ring3.
            let ptr = 0xFD00_0000 as *const u32;
            let _v = core::ptr::read_volatile(ptr);
        }
        puts(unsafe{core::str::from_utf8_unchecked(&__UBS_31)});
    }
    else if c == [b'i',b'n',b'i',b't',b'c',b't',b'l'] { sys_call(api::SYS_KERNEL_CMD, 100, 0, 0); }
    else if c == [b'c',b'p',b'u',b'i',b'n',b'f',b'o'] { sys_call(api::SYS_KERNEL_CMD, 101, 0, 0); }
    else if c == [b'l',b's',b'p',b'c',b'i'] { sys_call(api::SYS_KERNEL_CMD, 102, 0, 0); }
    else if c == [b'g',b'p',b'u',b'i',b'n',b'f',b'o'] { sys_call(api::SYS_KERNEL_CMD, 103, 0, 0); }
    else if c == [b'h',b'w',b'i',b'n',b'f',b'o'] { sys_call(api::SYS_KERNEL_CMD, 104, 0, 0); }
    else if c == [b't',b'a',b'r'] {
        let a = trim(args);
        sys_call(api::SYS_KERNEL_CMD, 105, a.as_ptr() as u32, a.len() as u32);
    }
    else if c == [b'r',b'e',b'b',b'o',b'o',b't'] { sys_call(api::SYS_KERNEL_CMD, 106, 0, 0); }
    else if c == [b's',b'h',b'u',b't',b'd',b'o',b'w',b'n'] { sys_call(api::SYS_KERNEL_CMD, 107, 0, 0); }
    else if c == [b'u',b's',b'e',b'r',b'm',b'o',b'd',b'e'] { puts(unsafe{core::str::from_utf8_unchecked(&__UBS_32)}); }
    else if c == [b'c',b'l',b'e',b'a',b'r'] { sys_call(api::SYS_CLEAR,0,0,0); }
    else { puts(unsafe{core::str::from_utf8_unchecked(&__UBS_33)}); }
}

pub fn exec_in_usermode(cmdline: &str) {
    unsafe {
        let bytes = cmdline.as_bytes();
        let mut n=0usize; while n<bytes.len() && n<CMD_BUF.len() { CMD_BUF[n]=bytes[n]; n+=1; }
        CMD_LEN = n;

        let entry = user_app_entry as *const () as usize as u32;
        #[unsafe(link_section=".user_builtins")]
        static mut APP_USER_STACK: [u8; 4096] = [0; 4096];
        let user_stack_top = core::ptr::addr_of!(APP_USER_STACK) as u32 + 4096 - 16;

        if let Some(tid) = crate::sched::add_user_task(entry, user_stack_top) {
            // Wait for task completion; let IRQ scheduler run tasks.
            while !crate::sched::task_is_done(tid) {
                core::arch::asm!("sti", "hlt", options(nomem, nostack));
            }
        } else {
            crate::desktop::term_print_line("no task slot");
        }
    }
}
