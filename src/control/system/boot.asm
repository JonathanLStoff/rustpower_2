; The boot program. The computer starts here with every register narrow.
; A robot wakes, asks for a disk, reads the system into $0800 and hands over.
text = $10
sector = $12
into = $14
naps = $16
bus = $0300

        clc
        xce
        rep #$30
        lda #bus
        mmu 1
        mmu 2
        lda #$0400
        mmu 6

        jsr console
        lda #$0020
        sta $0308
        stz $030A
        lda #$3250
        sta $030C
        sep #$20
        lda #1
        sta $0307
        rep #$20
        wai

        ldx #hat
        jsr say
        ldx #awake
        jsr say
        ldx #chin
        jsr say
        ldx #feet
        jsr say
        ldx #hello
        jsr say

look:   lda $00
        mmu 0
        lda $0383
        lsr
        bcs found

        jsr console
        ldx #asleep
        jsr say
        lda naps
        inc
        sta naps
        lsr
        lsr
        lsr
        lsr
        lsr
        and #$0006
        tax
        lda dreams,x
        tax
        jsr say
        wai
        wai
        bra look

found:  stz sector
        lda #$0800
        sta into
        jsr fetch
        bcs broken
        lda $0800
        cmp #$4652
        bne strange

        jsr console
        ldx #awake
        jsr say
        ldx #reading
        jsr say
more:   inc sector
        lda sector
        cmp $0802
        bcs done
        jsr fetch
        bcs broken
        jsr console
        sep #$20
        lda #26
        sta bus
        rep #$20
        lda sector
        tax
        lda #$3E3D
        sta $031F,x
        bra more
done:   jmp ($0804)

strange: ldx #blank
        bra shrug
broken: ldx #trouble
shrug:  phx
        jsr console
        ldx #dizzy
        jsr say
        plx
        jsr say
        ldy #60
rest:   wai
        dey
        bne rest
        bra again
again:  jmp look

console: lda $01
        mmu 0
        rts

; Reads one sector and moves it into memory. Carry set: the drive gave up.
fetch:  lda $00
        mmu 0
        lda sector
        sta $0380
        sep #$20
        lda #4
        sta $0382
        rep #$20
turn:   wai
        lda $0382
        and #$00FF
        beq copy
        cmp #4
        beq turn
        sec
        rts
copy:   ldx #0
        ldy #0
word:   lda $0300,x
        sta (into),y
        inx
        inx
        iny
        iny
        cpx #128
        bne word
        lda into
        clc
        adc #128
        sta into
        clc
        rts

; Writes the text at X: a row, a column, the letters and a zero.
say:    stx text
        ldy #0
        lda (text),y
        sep #$20
        sta bus
        xba
        rep #$20
        and #$00FF
        tax
        ldy #2
letter: sep #$20
        lda (text),y
        beq quiet
        sta $0310,x
        rep #$20
        inx
        iny
        bra letter
quiet:  rep #$20
        rts

hat:    .byte 17, 34
        .text "  .--^--."
        .byte 0
awake:  .byte 18, 34
        .text " [| o o |]"
        .byte 0
asleep: .byte 18, 34
        .text " [| - - |]"
        .byte 0
dizzy:  .byte 18, 34
        .text " [| x x |]"
        .byte 0
chin:   .byte 19, 34
        .text "  |  =  |"
        .byte 0
feet:   .byte 20, 34
        .text "  `-----'"
        .byte 0
hello:  .byte 22, 30
        .text "RUSTPOWER COMPUTER"
        .byte 0
reading: .byte 24, 24
        .text "  Oh good, a disk. Reading...   "
        .byte 0
blank:  .byte 24, 24
        .text " No system on that disk. Sorry. "
        .byte 0
trouble: .byte 24, 24
        .text " The drive lost its place. Hm.  "
        .byte 0

dreams: .word dream1, dream2, dream3, dream4
dream1: .byte 24, 24
        .text "No disk. I will nap until then. "
        .byte 0
dream2: .byte 24, 24
        .text "   Zzz... copper... zzz...      "
        .byte 0
dream3: .byte 24, 24
        .text "  A boot disk would wake me.    "
        .byte 0
dream4: .byte 24, 24
        .text "  Zzz... 1 + 1 = 10... zzz...   "
        .byte 0
