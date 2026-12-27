------------------------------- MODULE Paths -------------------------------
(***************************************************************************)
(* Prints the paths through Duatbound: in every kind of state, each step   *)
(* that is possible there. scripts/model.sh makes the tree in paths.txt    *)
(* from them, and a test takes every step of it in the real game.          *)
(***************************************************************************)
EXTENDS Duatbound, TLC

VARIABLE step      \* the last step, by its name

(***************************************************************************)
(* Kinds. Two states of one kind have the same buttons, and each of them   *)
(* does the same, so one of the two is enough for a test. A kind has only  *)
(* what matters on the page that is open.                                  *)
(***************************************************************************)
KindOfHour(hour) ==
    CASE hour \in Weighings -> "weighing"
      [] hour = LastHour -> "last"
      [] hour > LastHour -> "after the dawn"
      [] OTHER -> "plain"

KindOfArms(arms) == CASE arms = 1 -> "one" [] arms = Slots -> "full" [] OTHER -> "some"

KindOfRun ==
    LET hour == KindOfHour(run.hour) IN
    <<Tutorial, run.stage, paused, run.closed, hour,
      CASE run.stage \in {"levelup", "dawn"} ->
              <<run.levels, run.chests, run.weigh, run.heavy>>
        [] run.stage = "chest" -> <<run.chests, run.weigh, run.heavy>>
        [] run.stage = "shop" -> <<KindOfArms(run.arms)>>
        [] OTHER -> <<>>,
      hour = "plain" /\ run.book /\ run.stage \in {"shop", "hour"}, run.gifts,
      IF Tutorial THEN point ELSE 0>>

(* One thread through the whole night keeps the number of the hour.        *)
Thread ==
    IF /\ run.id # 0 /\ run.stage \in {"hour", "passed", "shop"}
       /\ run.arms = 1 /\ ~run.book /\ ~paused
    THEN run.hour ELSE 0

Kind ==
    CASE Shown = "title" ->
            <<"title", taught, choice = last, choice = "asleep",
              saved.stage, saved.closed, saved.book>>
      [] Shown = "choose" ->
            <<"choose", choice = last, choice = "asleep", saved = NoRun, saved.closed>>
      [] pages # <<>> ->
            <<pages, taught, Tutorial, run.stage, run.closed, saved = NoRun>>
      \* Somebody looked at another mummy and then went on with the run. Only
      \* the end of this run is new.
      [] choice # last -> <<run.stage, paused, choice = "asleep">>
      [] OTHER -> <<KindOfRun, saved = NoRun, Thread>>

(***************************************************************************)
(* What the test compares after every step: the page, the hour and the     *)
(* weapons, the same for the run in the storage, and the records.          *)
(***************************************************************************)
OfRun(r) ==
    IF r.id = 0 THEN ""
    ELSE " " \o ToString(r.hour) \o "/" \o ToString(r.arms)
         \o (IF r.gifts > 0 THEN "+" \o ToString(r.gifts) ELSE "")
         \o (IF r.mummy = "first" THEN "" ELSE " " \o r.mummy)

Text ==
    Shown \o OfRun(run)
    \o " | " \o (IF saved = NoRun THEN "-" ELSE saved.stage \o OfRun(saved))
    \o " | " \o ToString(Len(past)) \o " over, "
    \o ToString(Len(SelectSeq(past, LAMBDA line : line.won))) \o " won"

(* The fields of a record can come in any order. Here they have one, so    *)
(* that a state has one name.                                              *)
Fields(r) ==
    <<r.id, r.mummy, r.hour, r.stage, r.levels, r.chests, r.weigh, r.heavy,
      r.arms, r.book, r.gifts, r.closed>>

Name ==
    ToString(<<pages, Fields(run), Fields(saved), paused, choice, last, taught,
               count, point, [i \in 1..Len(past) |-> <<past[i].id, past[i].hour, past[i].won>>]>>)

(* One line for a step: where it starts, its name, where it leads, and     *)
(* what the test sees there.                                               *)
Tell == PrintT("STEP @ " \o Name \o " @ " \o step' \o " @ " \o Name' \o " @ " \o Text')

PathsInit == Init /\ step = ""

(* The steps that leave the bounds are printed too, and nothing after them. *)
PathsNext == Bounds /\
    \/ \E button \in Buttons : Press(button) /\ step' = button
    \/ Key /\ step' = "Escape"
    \/ \E l \in 0..MostLevels, c \in 0..MostChests, h \in BOOLEAN :
        /\ BossFalls(l, c, h)
        /\ step' = "Boss falls " \o ToString(l) \o " " \o ToString(c)
                    \o (IF h THEN " heavy" ELSE "")
    \/ MummyFalls /\ step' = "Mummy falls"
    \/ Reload /\ step' = "Reload"

PathsSpec == PathsInit /\ [][PathsNext]_<<vars, step>>

=============================================================================
