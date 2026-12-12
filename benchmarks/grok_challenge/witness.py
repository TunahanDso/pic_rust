"""Independent source-level witnesses. NOT a PIC execution or XC8 ABI model."""
def ack(m,n,depth=1):
    if m==0:return n+1,depth,1
    if n==0:
        value,peak,calls=ack(m-1,1,depth+1)
        return value,peak,calls+1
    inner,p1,c1=ack(m,n-1,depth+1)
    value,p2,c2=ack(m-1,inner,depth+1)
    return value,max(depth,p1,p2),1+c1+c2

def walk(head,nexts):
    seen=[]
    while head is not None:
        if head in seen:return seen,head
        seen.append(head)
        head=nexts[head]
    return seen,None

def main():
    value,depth,calls=ack(2,2)
    assert value==7
    print(f"Ackermann(2,2)={value}, source activation peak={depth}, calls={calls}; excludes main and ISR, not native stack measurement")
    nexts=[None]*8
    head=None
    for i in range(9):
        node=i&7
        nexts[node]=head
        head=node
        path,cycle=walk(head,nexts)
        print(f"push={i+1}, path={path}, repeated_node={cycle}")
        assert (cycle is None)==(i<8)
    assert cycle==0
    print("Ninth push creates a cycle: source list_checksum never reaches null if no other failure intervenes.")
    intcon=0xa0
    assert intcon&0x80 and intcon&0x20 and not intcon&0x40
    print("INTCON=0xA0: GIE=1 T0IE=1 PEIE=0; RCIF may be polled during a TMR0 ISR, but RX cannot independently trigger ISR.")
    print("No TRISA assignment in frozen C; PORTA latch writes are not proof of pin output.")
    print("Signed t0_ticks increment eventually overflows int16_t (C signed overflow not portable wrapping).")
    print("Bitfield allocation order is implementation-defined; test the actual target ABI, not host bit positions.")
if __name__=="__main__":main()
