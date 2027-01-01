: RAM? DUP @ >R 21930 OVER ! DUP @ 21930 = R> ROT ! ;
: MEASURE $2000 BEGIN DUP DUP IF RAM? THEN WHILE $2000 + REPEAT MEMTOP ! ;
: HELLO MEASURE PAGE ." RustForth 1.0, @TITLE@" CR CR FREE U. 8 EMIT ."  bytes free" CR GREET CR CR ABORT ;
: BACK CR ." Restarted. Your words are still here." CR ABORT ;
asm
begin:  ldx #$0200
        txs
        ldx #$0300
        txr
        lda #$0300
        mmu 1
        mmu 2
        lda #warm
        mmu 5
        mmu 6
        lda #10
        sta base
        jmp ($0010)
cold:   clc
        xce
        rep #$30
        ldx #fresh
        stx w
        jmp begin
fresh:  stz state
        stz cx
        stz cy
        stz dirty
        lda $0806
        sta dp
        lda $0808
        sta latest
        lda #$FFFF
        sta blk
        lda #3
        sta ioxaddr
        lda #4
        sta sortaddr
        ldx #w.HELLO+3
        txi
        nxt
warm:   clc
        xce
        rep #$30
        ldx #again
        stx w
        jmp begin
again:  ldx #w.BACK+3
        txi
        nxt
end
