//! Typed source places and access observations (CEP-07D2).
//! An observation describes lowering, not a proven runtime execution.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Projection { Whole, Field(u8), ConstantIndex(u8), DynamicIndex }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place { pub binding:usize, pub projection:Projection }
impl Place {
    /// Conservative overlap for the current flat record/byte-array model.
    /// Distinct bindings are disjoint at the source level even when storage
    /// is reused. This is not a claim about raw register aliases.
    pub fn may_overlap(&self,other:&Self)->bool{
        if self.binding!=other.binding{return false}
        match (&self.projection,&other.projection){
            (Projection::Field(a),Projection::Field(b))|
            (Projection::ConstantIndex(a),Projection::ConstantIndex(b))=>a==b,
            _=>true,
        }
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PlaceType{U8,Bool,U16,U32,Usize,Aggregate,Reference}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AccessKind{Initialize,CopyRead,Move,Write,IntrinsicWrite,BorrowShared,BorrowMut,DerefRead,DerefWrite}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct PlaceAccess{
    pub place:Place,
    pub ty:PlaceType,
    pub kind:AccessKind,
    pub line:usize,
    pub column:usize,
    /// Pre-relocation instruction boundary, not a final device PC.
    pub symbolic_pc:usize,
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn projection_overlap(){
        let p=|binding,projection|Place{binding,projection};
        let a=p(1,Projection::ConstantIndex(0));
        assert!(!a.may_overlap(&p(1,Projection::ConstantIndex(1))));
        assert!(a.may_overlap(&p(1,Projection::DynamicIndex)));
        assert!(a.may_overlap(&p(1,Projection::Whole)));
        assert!(!a.may_overlap(&p(2,Projection::Whole)));
        assert!(!p(3,Projection::Field(0)).may_overlap(&p(3,Projection::Field(1))));
    }
}
