use rustpic::{build,analyze_control_flow,analyze_source_flow,BindingLayout,TARGET,CLOCK_HZ,DEVICES,simulator::Machine};
fn run(s:&str)->u8{
    let b=build(s,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();m.run(50000).unwrap();
    assert!(m.stack.is_empty());m.latch(8)
}
#[test]
fn shared_slice_abi_reads_distinct_arrays_and_suffixes(){
    let s="fn pick(a:&[u16],i:usize)->u16{a[i]} fn main(){let a:[u16;3]=[256,65535,42];let b:[u16;2]=[1,2];let x=pick(&a,1);let y=pick(&a[1..],1);let z=pick(&b,0);if x==65535&&y==42&&z==1{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
    let r=analyze_control_flow(s,TARGET,CLOCK_HZ).unwrap();
    assert!(r.bindings.iter().any(|b|b.function=="pick"&&b.parameter&&b.layout==BindingLayout::SharedU16SliceParameter));
    assert!(analyze_source_flow(s,TARGET,CLOCK_HZ).unwrap().functions.iter().all(|f|f.facts.invalid_reads.is_empty()));
}
#[test]
fn empty_slice_and_len_preserve_target_usize(){
    let s="fn count(a:&[u16])->usize{a.len()} fn empty(a:&[u16])->bool{a.is_empty()} fn main(){let a:[u16;3]=[1,2,3];let x=count(&a[..]);let y=count(&a[2..]);let z=empty(&a[3..]);if x==3usize&&y==1usize&&z&&!empty(&a){write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn forwarded_slice_uses_same_descriptor_without_array_copy(){
    let s="fn first(a:&[u16])->u16{if a.is_empty(){return 0;}a[0]} fn wrapper(a:&[u16])->u16{first(a)} fn main(){let a:[u16;2]=[65535,42];let x=wrapper(&a);let y=wrapper(&a[1..]);let z=wrapper(&a[2..]);if x==65535&&y==42&&z==0{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn invalid_slice_index_traps_before_touching_memory(){
    for i in [2u16,256,65535]{
        let s=format!("fn get(a:&[u16],i:usize)->u16{{a[i]}} fn main(){{let a:[u16;2]=[1,2];write_reg(PORTD,42);let x=get(&a,{i}usize);write_reg(PORTD,99);loop{{}}}}");
        let b=build(&s,TARGET,CLOCK_HZ).unwrap();let mut m=Machine::from_build(&b).unwrap();m.run(5000).unwrap();
        assert_eq!(m.latch(8),42); // nonreturning fault keeps the call on stack
    }
}
#[test]
fn shared_slice_borrow_rejects_overlapping_mutation(){
    let s="fn f(a:&[u16],b:&mut u16){}fn main(){let mut a:[u16;2]=[1,2];f(&a,&mut a[1]);}";
    assert!(build(s,TARGET,CLOCK_HZ).unwrap_err().contains("borrow conflict"));
    let s="fn f(b:&mut u16,a:&[u16]){}fn main(){let mut a:[u16;2]=[1,2];f(&mut a[0],&a);}";
    assert!(build(s,TARGET,CLOCK_HZ).unwrap_err().contains("borrow conflict"));
}
#[test]
fn slice_restrictions_are_explicit(){
    for s in [
        "fn f(a:&mut [u16]){}fn main(){}",
        "fn f(a:&[u8]){}fn main(){}",
        "fn f(a:&[u16]){a[0]=1;}fn main(){}",
        "fn f(a:&[u16]){let b=a;}fn main(){}",
        "fn f(a:&[u16]){}fn main(){let a:[u16;2]=[1,2];f(&a[3..]);}",
        "fn f(a:&[u16]){}fn main(){let a:[u16;2]=[1,2];let i=1usize;f(&a[i..]);}",
        "fn f(a:&[u16]){}fn main(){let a:[u8;2]=[1,2];f(&a);}",
        "fn f(a:&[u16]){}fn main(){let a:[u16;2]=[1,2];f(&a[0..1]);}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn classic_profiles_compile_slice_abi(){
    for d in DEVICES{
        let s="fn first(a:&[u16])->u16{a[0]} fn main(){let a:[u16;2]=[42,0];if first(&a)==42{gpio_high();}loop{}}";
        assert!(build(s,d.id,CLOCK_HZ).is_ok(),"{}",d.id);
    }
}
