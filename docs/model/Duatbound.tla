----------------------------- MODULE Duatbound -----------------------------
(***************************************************************************)
(* Every way through the game: the pages, the run between its hours, the   *)
(* tutorial, and what the browser keeps. A fight is a single step here,    *)
(* and its result is left open. The properties hold for every fight.       *)
(*                                                                         *)
(* Names in brackets are the functions that a rule stands for, in          *)
(* crates/duat-web/src/flow.rs and crates/duat-core/src/run.rs.            *)
(***************************************************************************)
EXTENDS Naturals, Sequences

CONSTANTS
    LastHour,      \* the dawn comes after this hour
    Weighings,     \* the hours after which the heart is weighed
    MostHours,     \* the model stops here, some hours after the dawn
    MostRuns,      \* runs that the player starts
    MostLevels,    \* level-ups after one hour
    MostChests,    \* chests after one hour
    Slots,         \* weapons that the mummy can hold
    Repaired       \* the rules that differ from those of version 0.1.0, by name

VARIABLES
    pages,     \* the pages on top of the game, the visible one last
    run,       \* the run in memory
    saved,     \* the run in the storage of the browser
    paused,    \* the arena stands still
    choice,    \* the mummy that the player looks at
    last,      \* the mummy of the last run that was started
    taught,    \* the player finished the tutorial, or did not want it
    past,      \* the runs that are over, latest first
    count,     \* the runs that were started
    point      \* the thing that the ferryman explains, in the tutorial

vars == <<pages, run, saved, paused, choice, last, taught, past, count, point>>

(***************************************************************************)
(* Runs. The tutorial is the run with the number 0.                        *)
(***************************************************************************)
Mummies == {"first", "second", "asleep"}     \* the last one is still locked

NewRun(id, mummy) ==
    [id |-> id, mummy |-> mummy, hour |-> 1,
     stage |-> "hour",   \* "hour", "levelup", "chest", "passed", "guilty",
                         \* "shop", "fallen" or "dawn"
     levels |-> 0,       \* level-ups, chests and a weighing that still wait
     chests |-> 0,
     weigh |-> FALSE,
     heavy |-> FALSE,    \* more Sin than this weighing forgives
     arms |-> 1,         \* weapons
     book |-> FALSE,     \* the Book of Gates gives a level-up with every hour
     gifts |-> 0,        \* level-ups that it gave for this hour
     closed |-> FALSE]   \* the run is in the records

NoRun == [NewRun(0, "first") EXCEPT !.stage = "none"]

Tutorial == run.stage # "none" /\ run.id = 0
InHour == run.stage = "hour"
IsOver == run.stage \in {"fallen", "dawn"}
Between(stage) == stage \in {"levelup", "chest", "passed", "guilty", "shop"}

(* The next thing to do before the shop.                         [advance] *)
Advance(r) == [r EXCEPT !.stage =
    IF r.levels > 0 THEN "levelup"
    ELSE IF r.chests > 0 THEN "chest"
    ELSE IF ~r.weigh THEN "shop"
    ELSE IF r.heavy THEN "guilty" ELSE "passed"]

(* An hour begins.                                            [begin_hour] *)
WithGift(r) == [r EXCEPT !.gifts = IF r.book THEN @ + 1 ELSE @]

(* A run from the storage starts its hour again.                  [resume] *)
Resumed(r) == IF r.stage = "hour" /\ "gift" \notin Repaired THEN WithGift(r) ELSE r

GivenUp(r) == [r EXCEPT !.stage = "fallen"]                    \* [give_up]
IsWon(r) == r.stage = "dawn" \/ r.hour > LastHour

(* Writes a run into the records. One that went on after the dawn is there *)
(* already, on top.                                      [Progress::close] *)
Close(list, r) ==
    LET won == IsWon(r) \/ ("dawn" \in Repaired /\ r.closed)
        line == [id |-> r.id, hour |-> r.hour, won |-> won] IN
    IF ~r.closed THEN <<line>> \o list
    ELSE IF list # <<>> /\ list[1].won THEN [list EXCEPT ![1] = line]
    ELSE list

(***************************************************************************)
(* What the player sees.                                                   *)
(***************************************************************************)
Shown ==                                                       \* [content]
    IF pages # <<>> THEN pages[Len(pages)]
    ELSE IF InHour THEN (IF paused THEN "pause" ELSE "arena")
    ELSE IF paused \/ run.stage = "none" THEN "title"
    ELSE IF Tutorial /\ IsOver THEN "ready"
    ELSE run.stage

Fighting == Shown = "arena"                               \* [is_fighting]

(* What the ferryman waits for on the pages of the tutorial.      [points] *)
Waits ==
    CASE Tutorial /\ Shown = "levelup" -> <<"next", "next", "next", "take">>[point]
      [] Tutorial /\ Shown = "shop" ->
            <<"next", "buy", "next", "next", "next", "next", "next", "free">>[point]
      [] OTHER -> "free"

(* The buttons of every page. "Trade" stands for all that costs or gives   *)
(* gold and leads nowhere: relics, upgrades, locks and other wares. "Set"  *)
(* stands for the switches of the settings, and for the weapon and the     *)
(* difficulty of a new run.                                                *)
OnPage ==
    CASE Shown = "title" ->
            {"Open Choose", "Open Progress", "Open Help", "Open Settings"}
            \cup (IF saved = NoRun THEN {} ELSE {"Continue"})
      [] Shown = "welcome" -> {"Tutorial", "SkipTutorial", "Back"}
      [] Shown = "choose" ->
            {"Back", "Choose first", "Choose second", "Choose asleep"}
            \cup (IF choice = "asleep" THEN {} ELSE {"Set", "Start"})
      [] Shown = "settings" -> {"Back", "Set"}
      [] Shown = "progress" -> {"Back", "Open Progress"}
      [] Shown = "help" -> {"Back"} \cup (IF run = NoRun THEN {"Tutorial"} ELSE {})
      [] Shown = "arena" -> {"Pause"} \cup (IF Tutorial THEN {"SkipTutorial"} ELSE {})
      [] Shown = "pause" ->
            {"Resume", "Open Help", "Open Settings"}
            \cup (IF Tutorial THEN {"Leave"} ELSE {"Open Quit"})
      [] Shown = "menu" -> {"Back", "Open Help", "Open Settings", "Leave"}
      [] Shown = "quit" -> {"Back", "Leave", "Quit"}
      [] Shown = "levelup" -> {"Open Menu", "TakeLevelUp", "RerollLevelUp"}
      [] Shown = "chest" -> {"Open Menu", "TakeRelic", "SellRelic"}
      [] Shown = "passed" -> {"Open Menu", "TakeBoon"}
      [] Shown = "guilty" -> {"Open Menu", "AcceptVerdict"}
      [] Shown = "shop" ->
            {"Open Menu", "Depart", "Trade"}
            \cup (IF run.arms < Slots THEN {"Buy"} ELSE {})
            \cup (IF run.arms > (IF "unarmed" \in Repaired THEN 1 ELSE 0)
                  THEN {"Sell"} ELSE {})
            \cup (IF run.book \/ Tutorial THEN {} ELSE {"Buy the book"})
            \cup (IF Tutorial THEN {"SkipTutorial"} ELSE {})
      [] Shown = "fallen" -> {"Again", "Open Choose", "Leave"}
      [] Shown = "dawn" -> {"Again", "Open Choose", "SailOn", "Leave"}
      [] Shown = "ready" -> {"Open Choose", "Tutorial", "Leave"}

(* While the ferryman explains something, nothing else reacts.             *)
Buttons ==
    CASE Waits = "next" -> {"Next", "SkipTutorial"}
      [] Waits = "take" -> {"TakeLevelUp", "SkipTutorial"}
      [] Waits = "buy" -> {"Buy", "SkipTutorial"}
      [] OTHER -> OnPage

(***************************************************************************)
(* What a button does.                                              [obey] *)
(***************************************************************************)
Nothing == UNCHANGED vars

Open(page) ==                                                     \* [open]
    /\ pages' = IF Shown = page THEN pages ELSE Append(pages, page)
    /\ UNCHANGED <<run, saved, paused, choice, last, taught, past, count, point>>

(* Back to the title. The run stays in the storage.            [leave_run] *)
LeaveFor(stack) ==
    /\ run' = NoRun /\ paused' = TRUE /\ pages' = stack

(* Somebody who never played gets an offer first.                          *)
OpenChoose ==
    IF ~taught THEN Open("welcome")
    ELSE /\ LeaveFor(<<"choose">>)
         /\ UNCHANGED <<saved, choice, last, taught, past, count, point>>

Resume ==
    /\ paused' = FALSE
    /\ UNCHANGED <<pages, run, saved, choice, last, taught, past, count, point>>

Pause ==
    /\ paused' = TRUE
    /\ UNCHANGED <<pages, run, saved, choice, last, taught, past, count, point>>

Back ==                                                           \* [back]
    IF pages # <<>>
    THEN /\ pages' = SubSeq(pages, 1, Len(pages) - 1)
         /\ UNCHANGED <<run, saved, paused, choice, last, taught, past, count, point>>
    ELSE IF paused /\ InHour THEN Resume ELSE Nothing

Choose(mummy) ==
    /\ choice' = mummy
    /\ UNCHANGED <<pages, run, saved, paused, last, taught, past, count, point>>

(* The arena opens. The tutorial is never stored.             [enter_hour] *)
Enter(r) ==
    /\ run' = r /\ paused' = FALSE /\ pages' = <<>>
    /\ saved' = IF r.id = 0 THEN saved ELSE r

(* A run that waits in the storage ends here. It still counts.     [begin] *)
Begin(mummy) ==
    IF mummy = "asleep" THEN Nothing
    ELSE /\ Enter(NewRun(count + 1, mummy))
         /\ past' = IF saved = NoRun THEN past ELSE Close(past, GivenUp(saved))
         /\ choice' = mummy /\ last' = mummy /\ count' = count + 1
         /\ UNCHANGED <<taught, point>>

Continue ==                                                      \* [go_on]
    /\ Enter(Resumed(saved))
    /\ UNCHANGED <<choice, last, taught, past, count, point>>

StartTutorial ==
    /\ Enter(NewRun(0, "first")) /\ point' = 1
    /\ UNCHANGED <<choice, last, taught, past, count>>

SkipTutorial ==
    /\ LeaveFor(<<"choose">>) /\ taught' = TRUE
    /\ UNCHANGED <<saved, choice, last, past, count, point>>

Leave ==
    /\ LeaveFor(<<>>)
    /\ UNCHANGED <<saved, choice, last, taught, past, count, point>>

(* The player ends the run.                                                *)
Quit ==
    /\ LeaveFor(<<>>) /\ saved' = NoRun
    /\ past' = Close(past, GivenUp(run))
    /\ UNCHANGED <<choice, last, taught, count, point>>

(* Something in the run between two hours. After it, the ferryman goes on  *)
(* if he waited for it, and starts again on another page.            [act] *)
Act(r) ==
    /\ run' = r
    /\ saved' = IF Tutorial THEN saved ELSE r
    /\ point' = IF r.stage # run.stage \/ r.levels # run.levels THEN 1
                ELSE IF Waits \in {"take", "buy"} THEN point + 1 ELSE point
    /\ UNCHANGED <<pages, paused, choice, last, taught, past, count>>

Depart ==
    IF Tutorial
    THEN /\ run' = [run EXCEPT !.stage = "dawn"] /\ taught' = TRUE /\ point' = 1
         /\ UNCHANGED <<pages, saved, paused, choice, last, past, count>>
    ELSE /\ Enter(WithGift([run EXCEPT !.stage = "hour", !.hour = @ + 1]))
         /\ UNCHANGED <<choice, last, taught, past, count, point>>

Press(button) ==
    CASE button = "Open Choose" -> OpenChoose
      [] button = "Open Progress" -> Open("progress")
      [] button = "Open Help" -> Open("help")
      [] button = "Open Settings" -> Open("settings")
      [] button = "Open Menu" -> Open("menu")
      [] button = "Open Quit" -> Open("quit")
      [] button = "Back" -> Back
      [] button = "Choose first" -> Choose("first")
      [] button = "Choose second" -> Choose("second")
      [] button = "Choose asleep" -> Choose("asleep")
      [] button = "Start" -> Begin(choice)
      [] button = "Again" -> Begin(IF "again" \in Repaired THEN last ELSE choice)
      [] button = "Continue" -> Continue
      [] button = "Tutorial" -> StartTutorial
      [] button = "SkipTutorial" -> SkipTutorial
      [] button = "Next" ->
            /\ point' = point + 1
            /\ UNCHANGED <<pages, run, saved, paused, choice, last, taught, past, count>>
      [] button = "Pause" -> Pause
      [] button = "Resume" -> Resume
      [] button = "Leave" -> Leave
      [] button = "Quit" -> Quit
      [] button = "TakeLevelUp" -> Act(Advance([run EXCEPT !.levels = @ - 1]))
      [] button \in {"TakeRelic", "SellRelic"} ->
            Act(Advance([run EXCEPT !.chests = @ - 1]))
      [] button \in {"TakeBoon", "AcceptVerdict"} ->
            Act(Advance([run EXCEPT !.weigh = FALSE, !.heavy = FALSE]))
      [] button = "SailOn" -> Act(Advance(run))
      [] button = "Buy" -> Act([run EXCEPT !.arms = @ + 1])
      [] button = "Sell" -> Act([run EXCEPT !.arms = @ - 1])
      [] button = "Buy the book" -> Act([run EXCEPT !.book = TRUE])
      [] button = "Depart" -> Depart
      [] button \in {"RerollLevelUp", "Trade", "Set"} -> Nothing

(* Escape, Circle and Options do what fits the page.               [grant] *)
Key ==
    CASE Fighting -> Pause
      [] Between(Shown) -> Open("menu")
      [] OTHER -> Back

(***************************************************************************)
(* What the player does not decide.                                        *)
(***************************************************************************)
(* The boss of the hour falls.                    [finish_hour, leave_hour] *)
BossFalls(levels, chests, heavy) ==
    /\ Fighting
    /\ heavy => run.hour \in Weighings
    /\ Tutorial => levels = 1 /\ chests = 0 /\ ~heavy
    /\ LET r == [run EXCEPT !.levels = levels, !.chests = chests, !.heavy = heavy,
                            !.weigh = ~Tutorial /\ run.hour \in Weighings,
                            !.gifts = 0]
           dawn == [r EXCEPT !.stage = "dawn"] IN
       IF ~Tutorial /\ run.hour = LastHour
       THEN /\ run' = [dawn EXCEPT !.closed = TRUE]
            /\ past' = Close(past, dawn)
            /\ saved' = NoRun
       ELSE /\ run' = Advance(r)
            /\ saved' = IF Tutorial THEN saved ELSE run'
            /\ past' = past
    /\ UNCHANGED <<pages, paused, choice, last, taught, count, point>>

(* Nobody dies in the tutorial.                                            *)
MummyFalls ==
    /\ Fighting /\ ~Tutorial
    /\ run' = [GivenUp(run) EXCEPT !.closed = TRUE, !.gifts = 0]
    /\ past' = Close(past, GivenUp(run))
    /\ saved' = NoRun
    /\ UNCHANGED <<pages, paused, choice, last, taught, count, point>>

(* The page is loaded again, at any time. Only the storage stays.  [start] *)
Reload ==
    /\ LeaveFor(<<>>) /\ choice' = last /\ point' = 1
    /\ UNCHANGED <<saved, last, taught, past, count>>

(* A hidden page and a lost controller pause the arena, as the button does. *)

Init ==
    /\ pages = <<>> /\ run = NoRun /\ saved = NoRun /\ paused = TRUE
    /\ choice = "first" /\ last = "first" /\ taught = FALSE
    /\ past = <<>> /\ count = 0 /\ point = 1

Next ==
    \/ \E button \in Buttons : Press(button)
    \/ Key
    \/ \E l \in 0..MostLevels, c \in 0..MostChests, h \in BOOLEAN : BossFalls(l, c, h)
    \/ MummyFalls
    \/ Reload

Spec == Init /\ [][Next]_vars

(* The model looks no further than this.                                   *)
Bounds == count <= MostRuns /\ run.hour <= MostHours

(***************************************************************************)
(* Properties. README.md explains them.                                    *)
(***************************************************************************)
Ids(list) == {list[i].id : i \in 1..Len(list)}
Dawns(list) == {list[i].id : i \in {i \in 1..Len(list) : list[i].won}}

TypeOK ==
    /\ run.hour \in 1..(MostHours + 1) /\ run.arms \in 0..Slots
    /\ choice \in Mummies /\ last \in Mummies \ {"asleep"}
    /\ point \in 1..8
    /\ paused \in BOOLEAN /\ taught \in BOOLEAN

(* Each page opens at most once, and Back closes one after the other.      *)
PagesDoNotPileUp ==
    /\ Len(pages) <= 2
    /\ Len(pages) = 2 => pages[1] = "menu" /\ pages[2] \in {"help", "settings"}

(* A button that is on the page changes something.                         *)
EveryButtonWorks ==
    \A button \in Buttons \ {"RerollLevelUp", "Trade", "Set", "Open Progress",
                             "Choose first", "Choose second", "Choose asleep"} :
        ENABLED <<Press(button)>>_vars

(* Presses that lead to the title, without a keyboard.                     *)
Below ==
    CASE run.stage = "none" -> 0
      [] IsOver -> 1
      [] InHour -> (IF Tutorial THEN 1 ELSE 2) + (IF paused THEN 0 ELSE 1)
      [] OTHER -> 2

Way ==
    CASE pages = <<>> -> Below
      [] Shown \in {"menu", "quit"} -> 1
      [] Len(pages) = 2 -> 2
      [] OTHER -> 1 + Below

HomeIsNear ==
    /\ Way <= 3
    /\ Shown = "title" <=> Way = 0
    /\ Way > 0 => \E button \in Buttons : ENABLED (Press(button) /\ Way' = Way - 1)

(* A run that was started waits in the storage or is in the records.       *)
NoRunIsLost == \A id \in 1..count : id \in Ids(past) \/ saved.id = id

ARunCountsOnce == \A i, k \in 1..Len(past) : i # k => past[i].id # past[k].id

(* A dawn that somebody saw stays in the records.                          *)
ADawnStays == [][Dawns(past) \subseteq Dawns(past')]_vars

(* The tutorial leaves the run of the player and the records alone.        *)
TheTutorialTouchesNothing == [][Tutorial => UNCHANGED <<saved, past, count>>]_vars

(* Without a weapon, the boss cannot fall.                                 *)
NobodyGoesUnarmed == InHour => run.arms > 0

(* The Book of Gates gives one level-up for an hour, however often the     *)
(* page is loaded again.                                                   *)
TheBookGivesOnce == run.gifts <= 1

(* "Play again" starts the mummy that just played.                         *)
AgainIsTheSame == [][(IsOver /\ InHour') => run'.mummy = run.mummy]_vars

(* An hour begins when everything from the last one is done.               *)
AllInOrder == [][
    (run'.id = run.id /\ run'.hour # run.hour) =>
        /\ run'.hour = run.hour + 1
        /\ run.stage = "shop"
        /\ run.levels = 0 /\ run.chests = 0 /\ ~run.weigh]_vars

=============================================================================
