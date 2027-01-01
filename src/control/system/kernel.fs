\ RustForth: the system of the computer, written for its own processor.
\ A cell of a threaded word holds the address of machine code; I walks the cells, S holds numbers, R holds returns and loops.
\ Page zero: $10-$3F variables, $50 the typed line, $A8 the word being read, $E8-$FF digits on their way out.
hidden (STEP) LIT BRANCH 0BRANCH (DO) (?DO) (LOOP) (+LOOP) (S") (.") (.) (KEY) (VAR) (CON) (RUN) (DOES) (FORTUNES)
hidden CX CY NEWEST SRC #SRC HLD SEED MEMTOP BLK DIRTY DIGIT? LISTEN VOID HUH ?STACK HEADER LINK TEXT, AHEAD, LAND
hidden GREET INSIDE RAM? MEASURE HELLO BACK DISK DISKDO ASKED PIECE SORTRON CURSOR
asm
        .word $4652
        .word sectors
        .word start
        .word free
        .word last
w = $10
p = $12
q = $14
t = $16
line = $50
spelt = $A8
end

code (STEP)
        nxt
end
code EXIT
        rli
        nxt
end
code LIT
        nxa
        pha
        nxt
end
code BRANCH
        nxa
        tax
        txi
        nxt
end
code 0BRANCH
        nxa
        tax
        pla
        bne on
        txi
on:     nxt
end
code EXECUTE
        pla
        sta w
        jmp ($0010)
end

\ A loop keeps three cells on R: the index, the limit and where to go when it ends.
code (DO)
        nxa
        rha
        plx
        pla
        rha
        rhx
        nxt
end
code (?DO)
        nxa
        plx
        stx w
        ply
        cpy w
        beq skip
        rha
        rhy
        rhx
        nxt
skip:   tax
        txi
        nxt
end
code (LOOP)
        nxa
        tax
        lda 0,r
        inc
        sta 0,r
        cmp 2,r
        beq out
        txi
        nxt
out:    rla
        rla
        rla
        nxt
end
code (+LOOP)
        nxa
        sta w
        pla
        sta t
        lda 0,r
        sec
        sbc 2,r
        eor #$8000
        clc
        adc t
        bvs out
        lda 0,r
        clc
        adc t
        sta 0,r
        ldx w
        txi
        nxt
out:    rla
        rla
        rla
        nxt
end
code LEAVE
        rla
        rla
        rla
        tax
        txi
        nxt
end
code UNLOOP
        rla
        rla
        rla
        nxt
end
code I
        lda 0,r
        pha
        nxt
end
code J
        lda 6,r
        pha
        nxt
end

zvar DISKADDR 0
zvar SCREEN 1
zvar CX $18 cx
zvar CY $1A cy
zvar DP $1C dp
zvar LATEST $1E latest
zvar NEWEST $20
zvar STATE $22 state
zvar BASE $24 base
zvar >IN $26 toin
zvar SRC $28 src
zvar #SRC $2A nsrc
zvar HLD $2C
zvar SEED $2E
zvar MEMTOP $30
zvar BLK $32 blk
zvar DIRTY $34 dirty
zvar IOXADDR $36 ioxaddr
zvar SORTADDR $38 sortaddr
zvar TIB $50

code DUP
        lda 0,s
        pha
        nxt
end
code DROP
        pla
        nxt
end
code SWAP
        plx
        pla
        phx
        pha
        nxt
end
code OVER
        lda 2,s
        pha
        nxt
end
code ROT
        plx
        ply
        pla
        phy
        phx
        pha
        nxt
end
code -ROT
        pla
        plx
        ply
        pha
        phy
        phx
        nxt
end
code NIP
        pla
        sta 0,s
        nxt
end
code 2DROP
        pla
        pla
        nxt
end
code 2DUP
        lda 2,s
        pha
        lda 2,s
        pha
        nxt
end
code ?DUP
        lda 0,s
        beq no
        pha
no:     nxt
end
code >R
        pla
        rha
        nxt
end
code R>
        rla
        pha
        nxt
end
code R@
        lda 0,r
        pha
        nxt
end
code SP@
        tsx
        phx
        nxt
end
code PICK
        pla
        asl
        sta w
        tsx
        txa
        clc
        adc w
        tax
        lda $0000,x
        pha
        nxt
end

code @
        ldy #0
        lda (0,s),y
        sta 0,s
        nxt
end
code C@
        ldy #0
        lda (0,s),y
        and #$00FF
        sta 0,s
        nxt
end
code !
        ldy #0
        lda 2,s
        sta (0,s),y
        pla
        pla
        nxt
end
code C!
        ldy #0
        lda 2,s
        sep #$20
        sta (0,s),y
        rep #$20
        pla
        pla
        nxt
end
code +!
        ldy #0
        lda (0,s),y
        clc
        adc 2,s
        sta (0,s),y
        pla
        pla
        nxt
end
code COUNT
        ldy #0
        lda (0,s),y
        and #$00FF
        tax
        lda 0,s
        inc
        sta 0,s
        phx
        nxt
end
code CMOVE
        pla
        sta w
        pla
        sta q
        pla
        sta p
        ldy #0
on:     cpy w
        beq out
        sep #$20
        lda (p),y
        sta (q),y
        rep #$20
        iny
        bra on
out:    nxt
end
code FILL
        pla
        sta t
        pla
        sta w
        pla
        sta q
        ldy #0
on:     cpy w
        beq out
        sep #$20
        lda t
        sta (q),y
        rep #$20
        iny
        bra on
out:    nxt
end

code +
        pla
        clc
        adc 0,s
        sta 0,s
        nxt
end
code -
        lda 2,s
        sec
        sbc 0,s
        sta 2,s
        pla
        nxt
end
code 1+
        lda 0,s
        inc
        sta 0,s
        nxt
end
code 1-
        lda 0,s
        dec
        sta 0,s
        nxt
end
code 2*
        lda 0,s
        asl
        sta 0,s
        nxt
end
code 2/
        lda 0,s
        cmp #$8000
        ror
        sta 0,s
        nxt
end
code AND
        pla
        and 0,s
        sta 0,s
        nxt
end
code OR
        pla
        ora 0,s
        sta 0,s
        nxt
end
code XOR
        pla
        eor 0,s
        sta 0,s
        nxt
end
code INVERT
        lda 0,s
        eor #$FFFF
        sta 0,s
        nxt
end
code NEGATE
        lda 0,s
        eor #$FFFF
        inc
        sta 0,s
        nxt
end
code LSHIFT
        plx
        beq out
        lda 0,s
on:     asl
        dex
        bne on
        sta 0,s
out:    nxt
end
code RSHIFT
        plx
        beq out
        lda 0,s
on:     lsr
        dex
        bne on
        sta 0,s
out:    nxt
end
code *
        pla
        sta w
        pla
        clc
        mul w
        pha
        nxt
end
code UM*
        pla
        sta w
        pla
        clc
        mul w
        pha
        phd
        nxt
end
code U/MOD
        pla
        sta w
        beq no
        pla
        zea
        clc
        div w
        phd
        pha
        nxt
no:     ldx #w.VOID+3
        txi
        nxt
end
\ The quotient rounds down, so the remainder has the sign of the divisor.
code /MOD
        pla
        sta w
        beq no
        lda 0,s
        sea
        sec
        div w
        tay
        tda
        beq even
        eor w
        bpl same
        dey
        tda
        clc
        adc w
        bra even
same:   tda
even:   sta 0,s
        phy
        nxt
no:     ldx #w.VOID+3
        txi
        nxt
end
code */
        pla
        sta w
        pla
        sta t
        pla
        sec
        mul t
        sec
        div w
        pha
        nxt
end

asm
yes:    lda #$FFFF
        sta 0,s
        nxt
no:     lda #0
        sta 0,s
        nxt
end
code =
        pla
        cmp 0,s
        beq on
        jmp no
on:     jmp yes
end
code 0=
        lda 0,s
        beq on
        jmp no
on:     jmp yes
end
code 0<
        lda 0,s
        bmi on
        jmp no
on:     jmp yes
end
code U<
        pla
        sta w
        lda 0,s
        cmp w
        bcc on
        jmp no
on:     jmp yes
end
code <
        pla
        eor #$8000
        sta w
        lda 0,s
        eor #$8000
        cmp w
        bcc on
        jmp no
on:     jmp yes
end
: > SWAP < ;
: <> = 0= ;
: 2SWAP >R -ROT R> -ROT ;
: 2OVER 3 PICK 3 PICK ;
: / /MOD NIP ;
: MOD /MOD DROP ;
: ABS DUP 0< IF NEGATE THEN ;
: MIN 2DUP > IF SWAP THEN DROP ;
: MAX 2DUP < IF SWAP THEN DROP ;
: CELLS 2* ;
: TRUE -1 ;
: FALSE 0 ;
: BL 32 ;

\ Devices answer in the window at $0300, one at a time. Turning to another one ends the tick.
code BUS
        pla
        mmu 0
        nxt
end
code PAUSE
        wai
        nxt
end
code TICKS
        mmu $87
        pha
        nxt
end
code HCF
        stp
end

asm
turn:   lda $01
        mmu 0
        rts
\ Starts the screen's copier on the byte in A, and waits until it is done.
blit:   sep #$20
        sta $0307
        rep #$20
busy:   wai
        lda $0307
        and #$00FF
        bne busy
        rts
putc:   sta t
        jsr turn
        lda t
        and #$00FF
        cmp #13
        beq feed
        cmp #8
        beq back
        ldx cx
        sep #$20
        lda cy
        sta $0300
        lda t
        sta $0310,x
        rep #$20
        inx
        stx cx
        cpx #80
        bcs feed
        rts
back:   lda cx
        beq edge
        dec cx
edge:   rts
feed:   stz cx
        lda cy
        inc
        cmp #50
        bcc fits
        lda #$0100
        sta $0308
        stz $030A
        lda #$3150
        sta $030C
        lda #3
        jsr blit
        lda #$0020
        sta $0308
        lda #$3100
        sta $030A
        lda #$0150
        sta $030C
        lda #1
        jsr blit
        lda #49
fits:   sta cy
        rts
end
code EMIT
        pla
        jsr putc
        nxt
end
code PAGE
        jsr turn
        lda #$0020
        sta $0308
        stz $030A
        lda #$3250
        sta $030C
        lda #1
        jsr blit
        stz cx
        stz cy
        nxt
end
code AT-XY
        pla
        sta cy
        pla
        sta cx
        nxt
end
code KEY?
        jsr turn
        lda $0304
        sta t
        xba
        eor t
        and #$00FF
        beq none
        lda #$FFFF
none:   pha
        nxt
end
code (KEY)
        lda $0306
        and #$00FF
        pha
        sep #$20
        lda $0304
        inc
        and #15
        sta $0304
        rep #$20
        nxt
end
code CURSOR
        jsr turn
        sep #$20
        lda cx
        sta $0301
        lda cy
        sta $0302
        rep #$20
        nxt
end
: KEY CURSOR BEGIN KEY? 0= WHILE PAUSE REPEAT (KEY) ;
: CR 13 EMIT ;
: SPACE 32 EMIT ;
: SPACES 0 MAX 0 ?DO SPACE LOOP ;
: TYPE 0 ?DO COUNT EMIT LOOP DROP ;
: WAIT 0 ?DO PAUSE LOOP ;
: (S") R> COUNT 2DUP + >R ;
: (.") R> COUNT 2DUP + >R TYPE ;

: DECIMAL 10 BASE ! ;
: HEX 16 BASE ! ;
: HOLD -1 HLD +! HLD @ C! ;
: <# 256 HLD ! ;
: # BASE @ U/MOD SWAP DUP 9 > IF 7 + THEN 48 + HOLD ;
: #S BEGIN # DUP 0= UNTIL ;
: SIGN 0< IF 45 HOLD THEN ;
: #> DROP HLD @ 256 OVER - ;
: (.) DUP ABS <# #S SWAP SIGN #> ;
: . (.) TYPE SPACE ;
: U. <# #S #> TYPE SPACE ;
: .R >R (.) R> OVER - SPACES TYPE ;
: ? @ . ;
: DEPTH SP@ 512 SWAP - 2/ ;
: .S DEPTH 0 ?DO DEPTH 1- I - PICK . LOOP ;

: HERE DP @ ;
: ALLOT DP +! ;
: , HERE ! 2 ALLOT ;
: C, HERE C! 1 ALLOT ;

: RND SEED @ 25173 * 13849 + TICKS + DUP SEED ! UM* NIP ;

\ Reads the next word of the line in capitals, as a counted text at $A8.
code TOKEN
        ldy toin
        ldx #0
skip:   cpy nsrc
        bcs out
        lda (src),y
        and #$00FF
        iny
        cmp #33
        bcc skip
take:   cmp #97
        bcc keep
        cmp #123
        bcs keep
        and #$00DF
keep:   cpx #31
        bcs full
        inx
        sep #$20
        sta $00A8,x
        rep #$20
full:   cpy nsrc
        bcs out
        lda (src),y
        and #$00FF
        iny
        cmp #33
        bcs take
out:    sty toin
        txa
        sep #$20
        sta spelt
        rep #$20
        pea $00A8
        nxt
end
\ ( char -- address length ) the line up to that character
code PARSE
        ldy toin
        lda src
        clc
        adc toin
        sta p
        stz t
on:     cpy nsrc
        bcs out
        lda (src),y
        and #$00FF
        iny
        cmp 0,s
        beq out
        inc t
        bra on
out:    sty toin
        lda p
        sta 0,s
        lda t
        pha
        nxt
end
\ ( text -- text 0 | code 1 | code -1 ) 1 for a word that runs while another is being made
code FIND
        lda 0,s
        sta w
        ldx latest
try:    beq none
        stx p
        txa
        clc
        adc #2
        sta q
        sep #$20
        lda (q)
        and #$3F
        cmp (w)
        rep #$20
        bne next
        and #$003F
        tay
        sep #$20
same:   lda (w),y
        cmp (q),y
        bne other
        dey
        bne same
        rep #$20
        lda (q)
        sta t
        and #$003F
        sec
        adc q
        sta 0,s
        lda t
        and #$0080
        beq plain
        pea 1
        nxt
plain:  pea $FFFF
        nxt
other:  rep #$20
next:   lda (p)
        tax
        bra try
none:   pea 0
        nxt
end
code DIGIT?
        lda 0,s
        sec
        sbc #48
        bcc no
        cmp #10
        bcc on
        sbc #7
        cmp #10
        bcc no
on:     cmp base
        bcs no
        sta 0,s
        pea $FFFF
        nxt
no:     pea 0
        nxt
end
\ ( text -- number -1 | text 0 )
: NUMBER DUP COUNT OVER C@ 45 = DUP >R IF 1- SWAP 1+ SWAP THEN
  DUP 0= IF 2DROP R> DROP 0 EXIT THEN
  0 -ROT OVER + SWAP DO BASE @ * I C@ DIGIT? IF + ELSE 2DROP UNLOOP R> DROP 0 EXIT THEN LOOP
  R> IF NEGATE THEN NIP -1 ;

code QUIT
quit:   ldx #$0300
        txr
        ldx #w.LISTEN+3
        txi
        nxt
end
code ABORT
        ldx #$0200
        txs
        jmp QUIT.quit
end
: VOID ." Nobody divides by zero." CR ABORT ;
: HUH COUNT TYPE ." ? Never heard of it." CR ABORT ;
: ?STACK SP@ 512 SWAP U< IF ." The stack is empty." CR ABORT THEN ;
: ACCEPT >R 0 BEGIN KEY DUP 13 <> WHILE
    DUP 8 = OVER 127 = OR IF DROP DUP IF 1- 8 EMIT SPACE 8 EMIT THEN
    ELSE DUP 32 < OVER 126 > OR IF DROP
    ELSE OVER R@ < IF DUP EMIT >R 2DUP + R> SWAP C! 1+ ELSE DROP THEN THEN THEN
  REPEAT DROP R> DROP NIP ;
: REFILL TIB 78 ACCEPT #SRC ! TIB SRC ! 0 >IN ! SPACE ;
: INTERPRET BEGIN TOKEN DUP C@ WHILE
    FIND ?DUP IF STATE @ = IF , ELSE EXECUTE THEN
    ELSE NUMBER IF STATE @ IF ['] LIT , , THEN ELSE HUH THEN THEN ?STACK
  REPEAT DROP ;
: LISTEN STATE @ IF NEWEST @ DP ! 0 STATE ! THEN
  BEGIN REFILL INTERPRET STATE @ IF ." ..." ELSE ." ok" THEN CR AGAIN ;

\ A word made by CREATE or CONSTANT starts with a call to one of these, and its own cells follow.
code (VAR)
        pla
        inc
        pha
        nxt
end
code (CON)
        pla
        inc
        tax
        lda $0000,x
        pha
        nxt
end
code (RUN)
        plx
        inx
        pla
        inc
        pha
        rhi
        txi
        nxt
end
code (DOES)
        ldy #2
        lda (latest),y
        and #$003F
        clc
        adc latest
        adc #4
        sta p
        tix
        txa
        sta (p)
        rli
        nxt
end
: HEADER TOKEN DUP C@ 0= IF ." It needs a name." CR ABORT THEN
  HERE NEWEST ! LATEST @ , COUNT DUP C, 0 ?DO COUNT C, LOOP DROP ;
: LINK NEWEST @ LATEST ! ;
: CREATE HEADER 32 C, ['] (VAR) , LINK ;
: VARIABLE CREATE 0 , ;
: CONSTANT HEADER 32 C, ['] (CON) , , LINK ;
: ] -1 STATE ! ;
now: [ 0 STATE ! ;
: : HEADER 34 C, ['] (STEP) , ] ;
now: ; ['] EXIT , LINK 0 STATE ! ;
: IMMEDIATE LATEST @ 2 + DUP C@ 128 OR SWAP C! ;
now: RECURSE NEWEST @ 2 + COUNT 63 AND + , ;
now: DOES> ['] (DOES) , 32 C, ['] (RUN) , ;
: ' TOKEN FIND 0= IF HUH THEN ;
now: LITERAL ['] LIT , , ;
now: ['] ' ['] LIT , , ;
: CHAR 32 PARSE DROP C@ ;
now: [CHAR] CHAR ['] LIT , , ;
: TEXT, 34 PARSE DUP C, 0 ?DO COUNT C, LOOP DROP ;
now: ." STATE @ IF ['] (.") , TEXT, ELSE 34 PARSE TYPE THEN ;
now: S" STATE @ IF ['] (S") , TEXT, ELSE 34 PARSE THEN ;
now: ( 41 PARSE 2DROP ;
now: <backslash> #SRC @ >IN ! ;
: INSIDE STATE @ 0= IF ." Only inside a word." CR ABORT THEN ;
: AHEAD, INSIDE , HERE 0 , ;
: LAND HERE SWAP ! ;
now: IF ['] 0BRANCH AHEAD, ;
now: ELSE ['] BRANCH AHEAD, SWAP LAND ;
now: THEN LAND ;
now: BEGIN INSIDE HERE ;
now: UNTIL ['] 0BRANCH , , ;
now: AGAIN ['] BRANCH , , ;
now: WHILE ['] 0BRANCH AHEAD, SWAP ;
now: REPEAT ['] BRANCH , , LAND ;
now: DO ['] (DO) AHEAD, HERE ;
now: ?DO ['] (?DO) AHEAD, HERE ;
now: LOOP ['] (LOOP) , , LAND ;
now: +LOOP ['] (+LOOP) , , LAND ;

: WORDS CR LATEST @ BEGIN DUP WHILE DUP 2 + COUNT 63 AND
    CX @ OVER + 76 > IF CR THEN TYPE SPACE @ REPEAT DROP ;
: FREE MEMTOP @ HERE - ;

: IOX@ IOXADDR @ BUS $0300 @ ;
: IOX! IOXADDR @ BUS $0302 ! ;
: IOXSET IOXADDR @ BUS $0302 @ OR $0302 ! ;
: IOXRST INVERT IOXADDR @ BUS $0302 @ AND $0302 ! ;
