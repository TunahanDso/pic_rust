use rustpic::{build,analyze_control_flow,BindingLayout,PlaceType,Projection,AccessKind,TARGET,CLOCK_HZ,DEVICES,simulator::Machine};

fn run(s:&str)->u8{
    let b=build(s,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();
    m.run(10000).unwrap();assert!(m.stack.is_empty());m.latch(8)
}
#[test]
fn mixed_record_layout_and_field_operations(){
    let s="struct Controller{mode:u8,last:u16,checksum:u32,ready:bool} fn main(){let mut c=Controller{mode:7,last:65535,checksum:16777215,ready:false};c.last=c.last.wrapping_add(1);c.checksum=c.checksum.wrapping_add(1);c.ready=c.last==0;let n=c.mode;if c.ready&&c.checksum==16777216{write_reg(PORTD,n);}loop{}}";
    assert_eq!(run(s),7);
    let r=analyze_control_flow(s,TARGET,CLOCK_HZ).unwrap();
    assert_eq!(r.bindings[0].layout,BindingLayout::ScalarRecord("Controller".into(),vec![("mode".into(),PlaceType::U8),("last".into(),PlaceType::U16),("checksum".into(),PlaceType::U32),("ready".into(),PlaceType::Bool)]));
    assert!(r.accesses.iter().any(|a|a.place.projection==Projection::Field(2)&&a.ty==PlaceType::U32&&a.kind==AccessKind::CopyRead));
}
#[test]
fn wide_array_constant_and_dynamic_index(){
    let s="fn main(){let mut a:[u16;4]=[255,256,65535,0];let i=2u8;let n=a[i];a[i]=n.wrapping_add(2);a[0]=a[i];if a[0]==1&&a[1]==256&&a[2]==1&&a[3]==0{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
    let r=analyze_control_flow(s,TARGET,CLOCK_HZ).unwrap();
    assert_eq!(r.bindings[0].layout,BindingLayout::WideArray(4,2));
    assert!(r.accesses.iter().any(|a|a.place.projection==Projection::DynamicIndex&&a.ty==PlaceType::U16));
}
#[test]
fn repeated_array_initializer_and_copy(){
    let s="fn seed()->u32{0x12345678u32} fn main(){let mut a:[u32;3]=[seed();3];let b=a;a[1]=0u32;if a[1]==0&&b[1]==0x12345678u32&&a[2]==0x12345678u32{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn repeated_initializer_runs_once(){
    let s="fn seed()->u16{let n=read_reg(PORTD);write_reg(PORTD,n.wrapping_add(1));256u16} fn main(){write_reg(PORTD,0);let a:[u16;3]=[seed();3];if a[0]==256&&a[2]==256{let n=read_reg(PORTD);write_reg(PORTD,n);}loop{}}";
    assert_eq!(run(s),1);
}
#[test]
fn wide_record_move_semantics(){
    let s="struct M{x:u16,y:u32} fn main(){let a=M{x:256,y:65536};let b=a;if b.x==256&&b.y==65536{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
    for s in [
        "struct M{x:u16} fn main(){let a=M{x:1};let b=a;let n=a.x;}",
        "struct M{x:u16} fn main(){let mut a=M{x:1};let b=a;a.x=2;}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).unwrap_err().contains("use of moved or uninitialized binding"));}
}
#[test]
fn mismatches_and_static_bounds_are_rejected(){
    for s in [
        "fn main(){let a:[u16;2]=[1u32,2u32];}",
        "fn main(){let a:[u16;2]=[1,2];let b=a[2];}",
        "fn main(){let a:[u16;2]=[1,2];let b:[u32;2]=a;}",
        "fn main(){let a:[u16;2]=[1,2];let b:u8=a[0];}",
        "fn main(){let a:[u16;2]=[1,2];a[0]=3;}",
        "fn main(){let a:[u32;17]=[0;17];}",
        "struct M{x:u16} fn main(){let a=M{x:true};}",
        "struct M{x:bool} fn main(){let a=M{x:true};let b:u8=a.x;}",
        "struct M{x:u16} fn main(){let mut a=M{x:1};a.x=1u32;}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn dynamic_bounds_failure_halts_without_following_write(){
    let s="fn main(){write_reg(PORTD,7);let a:[u16;2]=[1,2];let i=3u8;let b=a[i];write_reg(PORTD,99);loop{}}";
    assert_eq!(run(s),7);
}
#[test]
fn all_classic_targets_compile_wide_aggregate(){
    for d in DEVICES{
        let s="struct C{last:u16} fn main(){let c=C{last:65535};let a:[u16;2]=[c.last,1];if a[0].wrapping_add(a[1])==0{gpio_high();}loop{}}";
        assert!(build(s,d.id,CLOCK_HZ).is_ok(),"{}",d.id);
    }
}
