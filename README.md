# Revision

A revision program for Windows and iPhone, written in Rust. It is an early alpha, so expect mistakes and changes. It covers:

- Pearson Edexcel A-Level Maths (9MA0)
- Pearson Edexcel A-Level Further Maths (9FM0), with Further Statistics 1 and Decision 1
- AQA A-Level Physics (7408), with Astrophysics
- OCR A-Level Computer Science (H446)

## On an iPhone

1. Open **https://edwardwyjo.github.io/revision/** in Safari.
2. Tap Share, then **Add to Home Screen**.
3. Open it from the new icon. After the first time it works offline.

It has the questions, flashcards, written questions, timed tests, space for working, a calculator and past papers. The exam boards do not let other sites fetch their papers, so save them from the boards' websites (the app links to each one), then add them on the **Papers** page, as many at once as you like. There is no calculator for Computer Science, because OCR does not allow one.

Progress stays on the phone. Use **More**, then **Save a copy**, to back it up or move it.

## On Windows

1. Download `Revision.zip` from [v0.2.0](https://github.com/EdwardWyJo/revision/releases/tag/v0.2.0).
2. Right-click it, choose **Extract All**, and put the `Revision` folder somewhere you will keep it, such as Documents.
3. Open `Revision.exe`.

It needs 64-bit Windows 10 or 11. It is not signed, so Windows may warn you the first time: choose **More info**, then **Run anyway**.

## Using it

1. Open **Topics** and mark what you have been taught and how sure you are of it. Topics marked "Not yet" stay out of your plan.
2. Each day, work through the plan on **Today**: flashcards, mixed practice, then one written question.
3. Go through **Mistakes** every few days. A question leaves the list once you can do it.
4. As the exams get closer, use **Timed test**, then do real past papers and log the marks in **Past papers**.

| Page | What it does |
| --- | --- |
| Practice | 217 question types with new numbers each time, marked at once, with worked solutions |
| Flashcards | Facts, definitions and formulae, brought back just before you would forget them. You can add your own |
| Written questions | Proofs and explanations that you mark against a mark scheme |
| Timed test | A test on one paper's topics, at that paper's pace |
| Formula booklet | The exam board's own booklet beside your work, for the subject you are on. Press F1 to open or close it, and Page Up or Page Down to turn the page |
| Formulae | What is in the exam booklet and what you must learn |

## Typing answers

Use the buttons under the answer box for roots, π, fractions, powers and standard form. Select part of your answer first to put it inside a root or fraction. What you type is shown as proper maths, so you can check it.

You can also type everything:

- Powers: `x^2`. Multiplication can be left out: `3x e^(2x)`.
- Roots and fractions: `sqrt(5)`, `3/4`. `pi` works too.
- Standard form: `3.2e-19` or `3.2 x 10^-19`.
- Any equivalent form of an algebraic answer is accepted.

## Your progress

Everything is saved in the `data` folder next to the program, on this computer only. Two computers do not share progress: to carry it over, close the program and copy the `data` folder across. A backup is kept for each of the last 21 days you used it, in `data/backups`. To go back to one, close the program and copy it over `data/progress.json`.

## Before you rely on it

- The questions, cards and mark schemes were written for this program. They are not official exam board material, so use real past papers as well.
- The Pearson exam dates come from its final summer 2027 timetable. The AQA and OCR dates come from school timetables. Check all of them against your own timetable. You can change them in Settings.
- The formula booklets belong to Pearson and AQA, so they are not included here. The program downloads each one from the exam board's website the first time you ask, and works offline after that. OCR does not give one for Computer Science.

## Changing it

Flashcards, formulae and written questions are plain text files in `content`. Question types are in `src/questions`. After a change:

```
cargo test
cargo build --release
```

Then copy `target/release/revision.exe` over `Revision.exe`.
