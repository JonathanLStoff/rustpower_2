\ What only the boot disk has: help, fortunes and a game.
asm
fortunes:
        .str "Rust never sleeps. Neither does this fan."
        .str "Never stand on a frame motor."
        .str "Sort first, ask questions later."
        .str "A loose wire is just a shy wire."
        .str "There are 10 kinds of miners."
        .str "Have you tried more solar panels?"
        .str "Your lamp is on. Inverted, but on."
        .str "Dig down. What could go wrong?"
end
code (FORTUNES)
        pea fortunes
        nxt
end
: FORTUNE (FORTUNES) 8 RND 0 ?DO COUNT + LOOP COUNT TYPE ;
: GUESS CR ." I have a number from 1 to 100." 100 RND 1+ BEGIN
    CR ." Your guess: " REFILL TOKEN NUMBER 0= IF DROP 0 THEN 2DUP <> WHILE
    OVER < IF ." Higher." ELSE ." Lower." THEN REPEAT
  2DROP ." That is it. You may keep the number." CR ;
: HELP CR ." 2 3 + .           sums go backwards here"
  CR ." : HI 72 EMIT ;    teaches me a word"
  CR ." IOX@ .  1 IOXSET  reads and drives an I/O expander"
  CR ." WORDS             lists all I know"
  CR ." FORTUNE  GUESS    for the long nights " ;
: GREET ." Type HELP if lost. " FORTUNE ;
