# Revision

A revision program for Windows and iPhone, written in Rust. It is an early alpha, so expect mistakes and changes. It covers:

- Pearson Edexcel A-Level Maths (9MA0)
- Pearson Edexcel A-Level Further Maths (9FM0), with Further Statistics 1 and Decision 1
- AQA A-Level Physics (7408), with Astrophysics, or AQA A-Level Chemistry (7405) in its place: turn on Alfie Mode in Settings
- OCR A-Level Computer Science (H446)

## On an iPhone

1. Open **https://edwardwyjo.github.io/revision/** in Safari.
2. Tap Share, then **Add to Home Screen**.
3. Open it from the new icon. After the first time it works offline.

It has the textbooks, questions, flashcards, written questions, timed tests, space for working, a calculator, the formula booklet and past papers. There is no calculator or formula booklet for Computer Science, because OCR does not allow one or give the other.

Progress is kept on the device. To keep it the same on every device you use, see [Your progress](#your-progress).

## In a browser on Windows

Open the same address in Edge or Chrome. It has everything the iPhone version has, laid out for a large screen, and you can type maths on your keyboard. In Edge, **Apps**, then **Install this site as an app**, gives it its own window and icon.

## Past papers

The exam boards own their papers, so none are included here or on the site.

- **The Windows program** fetches Pearson and AQA papers from the boards' own sites and keeps them in its `papers` folder. OCR only gives papers to a person using a browser, so Computer Science papers have to be added by hand: choose the file on the paper's page, or put it in the `papers` folder.
- **The phone and browser version** cannot fetch from the boards. It reads them from a private GitHub repository of your own called `revision-papers`, using a key you make once. The **Papers** page has the steps. You can also add PDFs or a zip yourself.

To free up space, open a paper and choose **Delete from this device**, or delete them all in **More** under **Saved papers**. Your answers and scores are kept.

Each question is shown on its own, without the answer lines, with space for working beside it. Each part opens with the kind of answer it needs: words, maths, a drawing, or writing on the question itself, where you can type into gaps, tick boxes and draw on figures.

## Checking your algebra

Type your working one step to a line, in **Practice**, **Check my algebra** or under any question, and press **Check my working**. It finds the first line that doesn't follow from the ones above and says why if it can. It compares values rather than methods, so any correct method passes. If it can't tell, it says so. It's off during timed tests and mock exams until you finish.

## The Windows program

This has everything the phone version has, and keeps your progress, daily backups and papers as files in its own folder. It works offline. It only goes online for papers it does not have yet, and to sync if you turn that on.

1. Download `Revision.zip` from [v0.14.0a](https://github.com/EdwardWyJo/revision/releases/tag/v0.14.0a).
2. Right-click it, choose **Extract All**, and put the `Revision` folder somewhere you will keep it, such as Documents.
3. Open `Revision.exe`.

It needs 64-bit Windows 11, or Windows 10 with Microsoft Edge WebView2. It is not signed, so Windows may warn you the first time: choose **More info**, then **Run anyway**.

## Using it

1. Open **Practice** and mark each topic with what you have been taught and how sure you are of it. Topics marked "Not taught" stay out of your plan.
2. Each day, do the **Cards** for each subject you are working on, then some mixed questions and a written question from **Practice**. **Books** explains any topic you are stuck on, and **Exams** counts down to each paper.
3. Look at **What to revise next** in **Practice**. It picks the topics where you are losing the most marks in questions and past papers.
4. When **Questions you got wrong** says some are ready, try them again. A question comes back three days after you get it wrong and leaves the list once you get it right.
5. As the exams get closer, use **Timed test**, then do whole past papers in **Papers**. **Mock exam** gives you a full paper on a clock that does not stop. Each marked paper gets an estimated grade.

| Page | What it does |
| --- | --- |
| Practice | 217 question types with new numbers each time, marked at once, with worked solutions |
| Flashcards | 1,049 facts, definitions and formulae, brought back just before you would forget them. You can add your own |
| Written questions | Proofs and explanations that you mark against a mark scheme |
| Timed test | A test on one paper's topics, at that paper's pace |
| Formula booklet | Built in and open beside your work, with search. Switch between the typed version and the official booklet |
| Formulae | Which Maths, Physics and Chemistry formulae are in the booklet and which you must learn |
| Required practicals | All 12 for AQA Physics (or Chemistry), each written up in full, at the bottom of the subject’s book |
| Simulations | 53 Physics experiments (or 10 for Chemistry) to run, take readings from and plot |
| Large data set | A guide to Edexcel’s weather data, with graphs, samples and questions that use the real file |
| OCR reference language and Little Man Computer | Guides, editors that run your code step by step, and 42 tasks that are checked for you |
| Logic gates | A guide, circuits, truth tables and Karnaugh maps for any expression, and questions |

To change how it looks, open **More**, then **Themes**. The page and the tab bar are chosen separately, so you can mix them.

## Typing answers

Use the buttons under the answer box for roots, π, fractions, powers and standard form. Select part of your answer first to put it inside a root or fraction. What you type is shown as proper maths, so you can check it.

You can also type everything:

- Powers: `x^2`. Multiplication can be left out: `3x e^(2x)`.
- Roots and fractions: `sqrt(5)`, `3/4`. `pi` works too.
- Standard form: `3.2e-19` or `3.2 x 10^-19`.
- Any equivalent form of an algebraic answer is accepted.

## Your progress

To share progress between devices, including papers you have started, turn on **Sync between your devices** in **More**. It goes through a private GitHub repository of your own called `revision-progress`, and the page has the steps. Everything is still saved on each device, so you can work offline.

The Windows program saves everything in the `data` folder next to it. You can also use **More**, then **Save a copy** and **Load a copy**. A backup is kept for each of the last 21 days you used it, in `data/backups`. To go back to one, close the program and copy it over `data/progress.json`.

## Before you rely on it

- The questions, cards and mark schemes were written for this program. They are not official exam board material, so use real past papers as well.
- The Pearson exam dates come from its final summer 2027 timetable. The AQA and OCR dates come from school timetables. Check all of them against your own timetable. You can change them in Settings.
- The formula booklet was typed out for this program from the Pearson and AQA booklets. Check it against your school’s copy before you rely on it. OCR does not give one for Computer Science, so those formulae only appear in the Computer Science book, flashcards and worked solutions. Computer Science questions have no hints.
- Estimated grades are a guide. Boards only set grade boundaries for the whole A-Level, so a paper is judged as if every paper went the same way. Where a series has no boundaries here, another year's are used and named. The Computer Science ones come from schools' and revision sites' copies, not from OCR directly.

## Changing it

Flashcards, formulae and written questions are plain text files in `content`. Question types are in `src/questions`. After a change:

```
cargo test
sh web/build.sh
cd win
cargo test
cargo build --release
```

Then copy `win/target/release/revision.exe` over `Revision.exe`.
