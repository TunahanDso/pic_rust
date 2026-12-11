use rustpic::{build,analyze_source_flow,SourceOp,TARGET,CLOCK_HZ,simulator::Machine};

fn run(source:&str)->u8{
    let b=build(source,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();m.run(5000).unwrap();m.latch(8)
}
#[test]
fn record_move_transfers_value_and_arrays_copy(){
    let src="struct Motor{speed:u8,dir:u8} fn main(){let m=Motor{speed:40,dir:2};let n=m;let a:[u8;2]=[1,2];let b=a;write_reg(PORTD,n.speed.wrapping_add(n.dir).wrapping_add(a[0]).wrapping_add(b[1]));loop{}}";
    assert_eq!(run(src),45);
    let r=analyze_source_flow(src,TARGET,CLOCK_HZ).unwrap();
    let id=r.bindings.iter().find(|b|b.name=="m").unwrap().id;
    assert!(r.functions[0].blocks.iter().any(|b|b.ops.contains(&SourceOp::Move(id))));
}
#[test]
fn use_after_move_is_rejected_by_normal_build(){
    for src in [
        "struct M{x:u8} fn main(){let a=M{x:1};let b=a;write_reg(PORTD,a.x);}",
        "struct M{x:u8} fn main(){let a=M{x:1};let b=a;let c=a;}",
        "struct M{x:u8} fn main(){let mut a=M{x:1};let b=a;a.x=2;}",
        "struct M{x:u8} fn main(){let a=M{x:1};let yes=read_reg(PORTA)==0;if yes{let b=a;}write_reg(PORTD,a.x);}",
        "struct M{x:u8} fn main(){let a=M{x:1};loop{let b=a;}}",
    ]{
        let e=build(src,TARGET,CLOCK_HZ).unwrap_err();
        assert!(e.contains("use of moved or uninitialized binding"),"{e}");
    }
}
#[test]
fn disjoint_branches_and_fresh_loop_records_are_valid(){
    let src="struct M{x:u8} fn main(){let a=M{x:42};let yes=true;if yes{let b=a;write_reg(PORTD,b.x);}else{let c=a;write_reg(PORTD,c.x);}loop{}}";
    assert_eq!(run(src),42);
    let src="struct M{x:u8} fn main(){loop{let a=M{x:7};let b=a;write_reg(PORTD,b.x);}}";
    assert_eq!(run(src),7);
}
#[test]
fn nominal_records_and_copy_array_length_checked(){
    for src in [
        "struct A{x:u8} struct B{x:u8} fn main(){let a=A{x:1};let b:B=a;}",
        "fn main(){let a:[u8;2]=[1,2];let b:[u8;3]=a;}",
    ]{assert!(build(src,TARGET,CLOCK_HZ).unwrap_err().contains("aggregate initializer type mismatch"));}
}
#[test]
fn source_shadowing_has_distinct_move_identity(){
    let src="struct M{x:u8} fn main(){let a=M{x:42};{let a=M{x:1};let b=a;write_reg(PORTD,b.x);}write_reg(PORTD,a.x);loop{}}";
    assert_eq!(run(src),42);
}
