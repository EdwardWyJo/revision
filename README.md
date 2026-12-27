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

It has the questions, flashcards, written questions, timed tests, space for working, a calculator, the formula booklet and past papers. There is no calculator or formula booklet for Computer Science, because OCR does not allow one or give the other.

Progress stays on the device. Use **More**, then **Save a copy**, to back it up or move it.

## In a browser on Windows

Open the same address in Edge or Chrome. It has everything the iPhone version has, laid out for a large screen, and you can type maths on your keyboard. In Edge, **Apps**, then **Install this site as an app**, gives it its own window and icon.

## Past papers

The exam boards own their papers, so they are not included here and cannot be put on the public site. Add your own copies once on the **Papers** page, as PDFs or as one zip, and they stay there. Each question is then shown on its own, without the answer lines, with blank space for working beside it.

## The Windows program

This has the same questions, flashcards and booklet. Doing past papers in full, the calculator and space for working are only in the browser version for now.

1. Download `Revision.zip` from [v0.4.0a](https://github.com/EdwardWyJo/revision/releases/tag/v0.4.0a).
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
| Flashcards | 1,049 facts, definitions and formulae, brought back just before you would forget them. You can add your own |
| Written questions | Proofs and explanations that you mark against a mark scheme |
| Timed test | A test on one paper's topics, at that paper's pace |
| Formula booklet | The formulae and statistical tables you are given in the exam, built in and open beside your work. Press F1 to open or close it, and Page Up or Page Down to turn the page |
| Formulae | Which Maths and Physics formulae are in the booklet and which you must learn |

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
- The formula booklet was typed out for this program from the Pearson and AQA booklets. Check it against your school’s copy before you rely on it. OCR does not give one for Computer Science, so those formulae only appear in hints, solutions and flashcards.

## Changing it

Flashcards, formulae and written questions are plain text files in `content`. Question types are in `src/questions`. After a change:

```
cargo test
cargo build --release
```

Then copy `target/release/revision.exe` over `Revision.exe`.
