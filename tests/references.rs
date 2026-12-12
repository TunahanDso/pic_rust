use rustpic::{build,analyze_control_flow,analyze_source_flow,BindingLayout,AccessKind,Projection,TARGET,CLOCK_HZ,DEVICES,simulator::Machine};
fn run(s:&str)->u8{
    let b=build(s,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();m.run(10000).unwrap();
    assert!(m.stack.is_empty());m.latch(8)
}
#[test]
fn shared_scalar_and_mutable_scalar_reference(){
    let s="fn main(){let mut x=40u8;{let r:&mut u8=&mut x;*r=(*r).wrapping_add(2);}let a=&x;let b=&x;if *a==*b{write_reg(PORTD,*a);}loop{}}";
    assert_eq!(run(s),42);
    let r=analyze_control_flow(s,TARGET,CLOCK_HZ).unwrap();
    let x=&r.bindings[0];let loan=&r.bindings[1];
    assert_eq!(loan.bank_zero_address,x.bank_zero_address);
    assert!(matches!(&loan.layout,BindingLayout::Reference{target,mutable:true,..} if target.binding==x.id));
    assert!(r.accesses.iter().any(|a|a.kind==AccessKind::DerefWrite&&a.place.binding==x.id));
    assert!(analyze_source_flow(s,TARGET,CLOCK_HZ).unwrap().functions[0].facts.invalid_reads.is_empty());
}
#[test]
fn wide_bool_and_usize_dereference(){
    let s="fn main(){let mut n=65535u16;let mut flag=false;let mut i=7usize;{let r=&mut n;*r=(*r).wrapping_add(1);let p=&mut flag;*p=*r==0;let j=&mut i;*j=(*j+1)%8;if *p&&*j==0{write_reg(PORTD,42);}}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn distinct_fields_and_indices_can_be_borrowed_mutably(){
    let s="struct C{a:u16,b:u8} fn main(){let mut c=C{a:255,b:1};let mut a:[u16;2]=[1,2];{let p=&mut c.a;let q=&mut c.b;let x=&mut a[0];let y=&mut a[1usize];*p=256;*q=40;*x=1;*y=2;*q=(*q).wrapping_add(*y as u8);}if c.a==256&&a[0]==1&&a[1]==2{write_reg(PORTD,c.b);}loop{}}";
    assert_eq!(run(s),42);
    let r=analyze_control_flow(s,TARGET,CLOCK_HZ).unwrap();
    assert!(r.accesses.iter().any(|a|a.kind==AccessKind::BorrowMut&&a.place.projection==Projection::Field(1)));
}
#[test]
fn reference_scope_release_and_loop(){
    let s="fn main(){let mut x=0u8;while x<3{let r=&mut x;*r=(*r).wrapping_add(1);}x=42;write_reg(PORTD,x);loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn conflicting_loans_and_direct_access_are_rejected(){
    for s in [
        "fn main(){let mut x=1u8;let a=&mut x;let b=&mut x;}",
        "fn main(){let mut x=1u8;let a=&x;let b=&mut x;}",
        "fn main(){let mut x=1u8;let a=&mut x;let b=&x;}",
        "fn main(){let mut x=1u8;let a=&mut x;write_reg(PORTD,x);}",
        "fn main(){let mut x=1u8;let a=&x;x=2;}",
        "fn main(){let mut x=1u8;let a=&mut x;x=2;}",
        "struct C{x:u8} fn main(){let c=C{x:1};let r=&c.x;let moved=c;}",
        "fn main(){let mut a:[u8;2]=[1,2];let r=&mut a[0];let i=1u8;write_reg(PORTD,a[i]);}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).unwrap_err().contains("borrow conflict"),"{s}");}
}
#[test]
fn invalid_reference_forms_rejected(){
    for s in [
        "fn main(){let x=1u8;let r=&mut x;}",
        "fn main(){let mut x=1u8;let r=&x;*r=2;}",
        "fn main(){let x=1u8;let r:&u16=&x;}",
        "fn main(){let x=1u8;let r=&x;let q=r;}",
        "fn main(){let r=&1u8;}",
        "fn main(){let a:[u8;2]=[1,2];let i=1u8;let r=&a[i];}",
        "fn main(){let a:[u8;2]=[1,2];let r=&a[2];}",
        "fn f()->&u8{let x=1u8;&x} fn main(){}",
        "fn main(){let mut x=1u8;let mut r=&mut x;}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn record_move_before_borrow_rejected(){
    let s="struct C{x:u8} fn main(){let c=C{x:1};let moved=c;let r=&c.x;write_reg(PORTD,*r);}";
    assert!(build(s,TARGET,CLOCK_HZ).unwrap_err().contains("use of moved or uninitialized binding"));
}
#[test]
fn static_reference_needs_no_pointer_ram_or_instructions(){
    let direct="fn main(){let x=42u8;write_reg(PORTD,x);loop{}}";
    let borrowed="fn main(){let x=42u8;let r=&x;write_reg(PORTD,*r);loop{}}";
    for d in DEVICES.iter().filter(|d|d.port_d){
        let a=build(direct,d.id,CLOCK_HZ).unwrap();
        let b=build(borrowed,d.id,CLOCK_HZ).unwrap();
        assert_eq!(a.hex,b.hex,"{}",d.id);
        assert_eq!(a.bank_zero_slots,b.bank_zero_slots);
    }
}
#[test]
fn references_compile_on_nine_profiles(){
    for d in DEVICES{
        assert!(build("fn main(){let mut x=0u8;{let r=&mut x;*r=1;}if x==1{gpio_high();}loop{}}",d.id,CLOCK_HZ).is_ok(),"{}",d.id);
    }
}
