use rustpic::{build,analyze_control_flow,analyze_source_flow,BindingLayout,TARGET,CLOCK_HZ,DEVICES,simulator::Machine};
fn run(s:&str)->u8{
    let b=build(s,TARGET,CLOCK_HZ).unwrap();
    let mut m=Machine::from_build(&b).unwrap();m.run(100000).unwrap();
    assert!(m.stack.is_empty());m.latch(8)
}
const PREFIX:&str="struct MovingAvg{buf:[u16;8],idx:usize} impl MovingAvg{fn push(&mut self,input:u16){self.buf[self.idx]=input;self.idx=(self.idx+1)%self.buf.len();} fn get(&self,i:usize)->u16{self.buf[i]}}";
#[test]
fn ring_buffer_preserves_order_and_wraps(){
    let s=format!("{PREFIX} fn main(){{let mut f=MovingAvg{{buf:[0;8],idx:0}};let mut i=0usize;while i<9{{f.push(i as u16);i=i+1;}}if f.get(0)==8&&f.get(1)==1&&f.get(7)==7&&f.idx==1usize{{write_reg(PORTD,42);}}loop{{}}}}");
    assert_eq!(run(&s),42);
    let r=analyze_control_flow(&s,TARGET,CLOCK_HZ).unwrap();
    let f=r.bindings.iter().find(|b|b.name=="f").unwrap();
    assert_eq!(f.layout,BindingLayout::AggregateRecord("MovingAvg".into(),vec![("buf".into(),BindingLayout::WideArray(8,2)),("idx".into(),BindingLayout::Usize)]));
    assert!(analyze_source_flow(&s,TARGET,CLOCK_HZ).unwrap().functions.iter().all(|f|f.facts.invalid_reads.is_empty()));
}
#[test]
fn same_array_method_can_update_distinct_owners(){
    let s="struct C{a:[u16;2],idx:usize} impl C{fn put(&mut self,v:u16){self.a[self.idx]=v;}fn get(&self)->u16{self.a[self.idx]}} fn main(){let mut a=C{a:[0;2],idx:0};let mut b=C{a:[0;2],idx:1};a.put(65535);b.put(42);if a.get()==65535&&b.get()==42{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn mixed_fields_and_byte_wide_array_initializers(){
    let s="struct C{tag:u8,a:[u8;2],b:[u32;2],idx:usize} fn main(){let a:[u8;2]=[7,9];let mut c=C{tag:42,a:a,b:[1,4294967295],idx:1};c.a[c.idx]=42;c.b[c.idx]=c.b[1].wrapping_add(1);if c.tag==42&&c.a[0]==7&&c.a[1]==42&&c.b[1]==0&&c.b.len()==2usize{write_reg(PORTD,42);}loop{}}";
    assert_eq!(run(s),42);
}
#[test]
fn dynamic_bounds_fault_prevents_neighbor_corruption(){
    for idx in [2,256,65535]{
        let s=format!("struct C{{a:[u16;2],sentinel:u8}} fn main(){{let mut c=C{{a:[0;2],sentinel:42}};write_reg(PORTD,c.sentinel);let i={idx}usize;c.a[i]=65535;write_reg(PORTD,99);loop{{}}}}");
        assert_eq!(run(&s),42);
    }
}
#[test]
fn record_array_owner_and_type_checks(){
    for s in [
        "struct C{a:[u16;2]} fn main(){let c=C{a:[0;2]};c.a[0]=1;}",
        "struct C{a:[u16;2]} impl C{fn f(&self){self.a[0]=1;}}fn main(){}",
        "struct C{a:[u16;2]} fn main(){let c=C{a:[0;3]};}",
        "struct C{a:[u16;2]} fn main(){let c=C{a:[0;2]};let x=c.a[2];}",
        "struct C{a:[u16;2]} fn main(){let c=C{a:[0;2]};let moved=c;let x=c.a[0];}",
        "struct C{a:[u16;2]} fn main(){let c=C{a:[0;2]};let moved=c;let x=c.a.len();}",
        "struct C{a:[u32;17]} fn main(){}",
        "struct C{a:[bool;2]} fn main(){}",
    ]{assert!(build(s,TARGET,CLOCK_HZ).is_err(),"{s}");}
}
#[test]
fn array_fields_respect_whole_record_call_loans(){
    let s="struct C{a:[u16;2],idx:usize} fn f(c:&mut C,n:u16){} fn main(){let mut c=C{a:[0;2],idx:0};f(&mut c,c.a[0]);}";
    assert!(build(s,TARGET,CLOCK_HZ).unwrap_err().contains("borrow conflict"));
}
#[test]
fn classic_profiles_compile_record_array_fields(){
    for d in DEVICES{
        let s="struct C{a:[u16;2]} impl C{fn get(&self,i:usize)->u16{self.a[i]}} fn main(){let c=C{a:[0,42]};if c.get(1)==42{gpio_high();}loop{}}";
        assert!(build(s,d.id,CLOCK_HZ).is_ok(),"{}",d.id);
    }
}
