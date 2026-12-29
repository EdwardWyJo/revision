<div align="center">

# Revision

**Everything you need to revise four A-Levels, on your phone or your PC.**

[Open it in a browser](https://edwardwyjo.github.io/revision/) · [Download for Windows](https://github.com/EdwardWyJo/revision/releases/tag/v0.15.3a) · [All versions](https://github.com/EdwardWyJo/revision/releases)

</div>

Revision has a textbook, practice questions, flashcards, whole past papers and a calculator in one place, so you can do a full paper on a phone without paper, a pen or a separate calculator. It is written in Rust and works offline.

| Subject | Course |
| --- | --- |
| Maths | Pearson Edexcel 9MA0 |
| Further Maths | Pearson Edexcel 9FM0, with Further Statistics 1 and Decision 1 |
| Physics | AQA 7408, with Astrophysics |
| Chemistry | AQA 7405, in place of Physics when [Alfie Mode](#alfie-mode) is on |
| Computer Science | OCR H446 |

> [!NOTE]
> This is an alpha version. Expect some mistakes and changes, and see [Before you rely on it](#before-you-rely-on-it).

## Contents

- [Install it](#install-it)
- [Your first ten minutes](#your-first-ten-minutes)
- [The six pages](#the-six-pages)
- [Practising](#practising)
- [Books](#books)
- [Past papers](#past-papers)
- [Typing answers](#typing-answers)
- [Checking your algebra](#checking-your-algebra)
- [The calculator](#the-calculator)
- [Progress and syncing](#progress-and-syncing)
- [Settings and themes](#settings-and-themes)
- [If something goes wrong](#if-something-goes-wrong)
- [Before you rely on it](#before-you-rely-on-it)
- [Changing it](#changing-it)

## Install it

### iPhone

1. Open **https://edwardwyjo.github.io/revision/** in Safari.
2. Tap **Share**, then **Add to Home Screen**.
3. Open it from the new icon. After the first time, it works offline.

### Windows program

1. Download `Revision.zip` from [v0.15.3a](https://github.com/EdwardWyJo/revision/releases/tag/v0.15.3a).
2. Right-click it, choose **Extract All**, and put the `Revision` folder somewhere you will keep it, such as Documents.
3. Open `Revision.exe`.

It needs 64-bit Windows 11, or Windows 10 with Microsoft Edge WebView2. It isn't signed, so Windows may warn you the first time: choose **More info**, then **Run anyway**.

To update, download the new zip and copy its `Revision.exe` over your old one. Keep your `data` and `papers` folders, because they hold your progress and papers.

### Browser on Windows

Open the same address in Edge or Chrome. In Edge, **Apps**, then **Install this site as an app**, gives it its own window and icon.

### Which one to use

All three have the same content and features. They differ in where things are kept:

| | iPhone and browser | Windows program |
| --- | --- | --- |
| Progress | On the device | In the `data` folder beside the program, with daily backups |
| Pearson and AQA papers | From your private GitHub repository | Fetched from the exam boards' own sites |
| OCR papers | From your private GitHub repository | Added by hand |
| Internet | Only for papers not saved yet, and syncing | Only for papers not saved yet, and syncing |

## Your first ten minutes

1. **Mark what you've been taught.** Open **Practice**, choose a subject, and under **Topics** say how sure you are of each one. Topics marked "Not taught" stay out of your plan.
2. **Check your exam dates.** The **Exams** page counts down to each paper. Use **Change exam dates** if yours differ.
3. **Set up past papers.** On a phone or in a browser, open **Papers** and [connect your key](#connecting-your-papers). The Windows program needs no setup for Pearson and AQA papers.
4. **Turn on syncing** if you use more than one device. See [Progress and syncing](#progress-and-syncing).
5. **Make a plan.** In **Practice**, open **Revision plan** for what to do each day up to your exams.

### A routine that works

| When | What to do |
| --- | --- |
| Every day | The day's **Cards** for each subject you're working on, then a **Quick session** |
| A few times a week | **10 mixed questions** and a **Written question** |
| When you're stuck on a topic | Read it in **Books**, then practise that topic |
| Every week | **Questions you got wrong**, **What to revise next** and **Your week** |
| As exams get closer | **Timed tests**, then whole past papers, then **Mock exams** |

## The six pages

| Page | What it's for |
| --- | --- |
| **Exams** | Days left until every paper |
| **Practice** | Questions, tests, your plan and what to work on next |
| **Books** | A textbook for every topic, plus practicals, simulations and coding tools |
| **Papers** | Past papers, answered and marked inside the app |
| **Cards** | Flashcards, kept separate for each subject |
| **More** | Settings, themes, syncing and backups |

The calculator and search icons are at the top right. Search looks through everything at once.

## Practising

Choose a subject at the top of **Practice**, then:

| Choose | To get |
| --- | --- |
| **Revision plan** | What to do each day up to your exams |
| **Quick session** | Cards, old mistakes and weak topics in 5, 10 or 20 minutes |
| **10 mixed questions** | Questions from every topic you've been taught |
| **Written question** | A proof or explanation, which you mark against a mark scheme |
| **Check my algebra** | Your own working checked line by line |
| **Timed test** | A test on one paper's topics at that paper's pace, marked at the end |
| **Questions you got wrong** | Your mistakes. Each comes back three days later and leaves once you get it right |
| **Why you lose marks** | Your reasons for lost marks, and what to do about them |
| **What to revise next** | The topics losing you the most marks in questions and papers |

There are 237 types of question, with new numbers each time. Each is marked at once and has a worked solution.

**Cards** has 1,101 facts, definitions and formulae. Each comes back just before you would forget it, and new ones are added a few at a time. Press **New card** to write your own.

## Books

Each subject has a textbook written for this app, split by topic, with worked examples. At the bottom of each subject's book is a separate **Practise and explore** part:

| Subject | What's there |
| --- | --- |
| Maths | A guide to Edexcel's large data set, with graphs, samples and questions that use the real file |
| Physics | All 12 required practicals written up in full, and 53 experiments to run, take readings from and plot |
| Chemistry | All 12 required practicals written up in full, and 10 experiments |
| Computer Science | OCR reference language and Little Man Computer, with editors that run your code step by step and 42 tasks that are checked for you. Logic gates, with circuits, truth tables and Karnaugh maps |

The formula booklet for Maths, Physics and Chemistry is built in and opens beside your work. You can switch between the typed version, which you can search, and the official one. Computer Science has no formula booklet or calculator, because OCR doesn't give either.

## Past papers

There are 140 papers, counting both Physics and Chemistry, each split into questions. The exam boards own them, so none are included here or on the site.

### Connecting your papers

A phone or browser can't fetch from the exam boards, so it reads your papers from a private GitHub repository called `revision-papers`. You do this once on each device:

1. On GitHub, signed in as yourself, make a new fine-grained key. The **Papers** page links straight to it.
2. Under **Repository access**, choose **Only select repositories**, then `revision-papers` and `revision-progress`.
3. Check **Contents** says **Read and write**, then generate the key and copy it.
4. Paste it into **Papers** and press **Connect**.

Each paper is saved the first time you open it. To have them all offline, choose **Save them all on this device** in **More** (about 190 MB).

> [!IMPORTANT]
> Treat the key like a password. Anyone who has it can open those two repositories.

In the **Windows program**, Pearson and AQA papers download when you first open them. OCR only gives papers to a person using a browser, so add those by hand: choose the file on the paper's page, or put it in the `papers` folder.

### Doing a paper

- **Start** lets you stop and carry on later, on any synced device. **Sit it as a mock exam** starts a clock that keeps going even if you close the app, and locks your answers when time runs out.
- Each question is shown on its own, with a space for working beside it.
- Every part has its own answer. Choose **Words**, **Maths** or **Draw**. Where a question has gaps, boxes or a figure, you can also write **On the question**.
- Press the question number at the top to jump to another question. Use the flag to mark one to come back to.
- Before you finish, you're shown anything you flagged and any part you left blank.

### Marking it

1. Multiple choice is marked for you.
2. For everything else, your answer is shown beside the official mark scheme, opened at that question. Choose how many marks you got for each part.
3. If you lost marks, you can say why. That feeds **Why you lose marks**.
4. You get a mark, a percentage, an estimated grade and the topics that cost you marks. You can then retry only the questions you dropped marks on, without changing your score.

To free up space, open a paper and choose **Delete from this device**, or delete them all in **More**, under **Saved papers**. Your answers and scores are kept.

## Typing answers

Tap an answer to open the maths keys. **123** has numbers, fractions, roots and powers, **f(x)** has functions and symbols, and **abc** has letters. Tap ⇧ for one capital, or tap it twice quickly to keep capitals on.

What you type is shown as proper maths, and any equivalent form of an algebraic answer is accepted.

On a keyboard:

| To get | Type |
| --- | --- |
| A power | `^`, as in `x^2` |
| A fraction | `/`, as in `3/4` |
| A square root | `sqrt`, as in `sqrt(5)` |
| π or θ | `pi` or `theta` |
| Multiply | `*`, or nothing at all, as in `3x` |
| A function | `sin(`, `ln(` and so on |
| Out of a fraction or power | The right arrow |
| Finish the answer | Enter |

## Checking your algebra

Type your working one step to a line, in **Check my algebra** or under any Maths or science question, then press **Check my working**. It finds the first line that doesn't follow from the ones above and says why if it can.

It compares values, not methods, so any correct method passes. If it can't tell, it says so. It's off during timed tests and mock exams until you finish.

## The calculator

The calculator is modelled on the Casio fx-CG100. It's here for Maths, Further Maths, Physics and Chemistry, and opens on its own or beside a question. It is not made or approved by Casio.

| App | What it does |
| --- | --- |
| **Calculate** | Exact fractions, surds and multiples of π, calculus, sums, complex numbers, vectors and matrices |
| **Statistics** | One and two variable statistics, and regression |
| **Distribution** | Normal, binomial, Poisson and more, forwards and inverse |
| **Graph&Table** | Up to six graphs, with roots, turning points, intersections and tables |
| **Equation** | Polynomials, simultaneous equations and solving numerically |
| **Database** | Physical constants, ready to use in a calculation |

### Keys worth knowing

| Press | To |
| --- | --- |
| **EXE** | Work it out |
| **FORMAT** | Change the answer between exact, decimal, standard form and others |
| **SHIFT**, then **EXE** | Get a decimal answer straight away |
| **SETTINGS** | Change degrees or radians, decimal places, complex numbers and fraction style |
| **CATALOG** | Find any function, such as an integral or a matrix |
| **TOOLS** | Do more with what's on the screen |
| **VARIABLE** | Store and reuse values, or use a saved graph as a function |
| **SHIFT**, then **DEL** | Put what comes next inside a root, fraction or function |
| **SHIFT**, then **0** | Highlight part of a calculation to copy or cut. Paste it with **SHIFT**, then **.** |
| **AC** | Clear the line |
| **SHIFT**, then **AC** | Turn it off, which closes it |

On a PC you can type into it: Enter is **EXE**, `/` is a fraction, `^` is a power, and Esc closes it.

> [!TIP]
> Check for degrees or radians at the top of the screen before any trigonometry. It's the easiest way to lose marks with a correct method.

## Progress and syncing

Everything is saved on each device as you go. To keep your phone and PC the same, including papers you've started:

1. Make a private GitHub repository called `revision-progress`.
2. Use a key that covers it, as in [Connecting your papers](#connecting-your-papers).
3. Turn on **Sync between your devices** in **More**, on each device.

You can still work offline. Changes are sent when you're next online. Update every device around the same time, because an older version may not understand progress saved by a newer one.

**Backups.** **Save a copy** and **Load a copy** in **More** work everywhere. The Windows program also keeps a backup for each of the last 21 days you used it, in `data/backups`. To go back to one, close the program and copy it over `data/progress.json`.

## Settings and themes

In **More**, **Settings** has exam dates, how many new cards you get each day, syncing, backups and saved papers. **Themes** has light or dark, 18 themes, the look of the tab bar and the text size. Each is chosen separately, so you can mix them. The themes under "Always dark" stay dark whatever you pick.

### Alfie Mode

This swaps AQA Physics for AQA Chemistry everywhere: books, questions, cards, papers, practicals and the data booklet. Turn it on in **More**, under **Subjects**. Physics progress is kept for if you change back, and syncing uses a separate folder, so the two never mix.

## If something goes wrong

| Problem | Try |
| --- | --- |
| Papers won't open on a phone | Check you're online the first time you open one. Then check the key in **More**: it may have run out, or not cover `revision-papers` |
| "Your key can't save to revision-progress yet" | Edit the key on GitHub and set **Contents** to **Read and write** |
| You removed your key | Choose **Add a key** in **More**, under **Papers** |
| The app looks out of date | Close it fully and open it again while online, twice if needed |
| Windows says it protected your PC | Choose **More info**, then **Run anyway** |
| The Windows program doesn't open | Install Microsoft Edge WebView2 from Microsoft's site |
| A Computer Science paper is missing in the Windows program | Add the file from the paper's page, or put it in `papers` |
| The calculator gives a strange trigonometry answer | Check it's in the right one of degrees and radians |
| You found a mistake | [Open an issue](https://github.com/EdwardWyJo/revision/issues) with the page or question it's on |

## Before you rely on it

- The books, questions, cards and their mark schemes were written for this program. They aren't official exam board material, so use real past papers as well.
- The Pearson exam dates come from its final summer 2027 timetable. The AQA and OCR dates come from school timetables. Check them all against your own timetable.
- The typed formula booklets were copied out by hand from the Pearson and AQA ones. Check them against the official version before you rely on them.
- Estimated grades are a guide. Boards only set boundaries for the whole A-Level, so a paper is judged as if every paper went the same way. Where a series has no boundaries here, another year's are used and named. The Computer Science ones come from schools' and revision sites' copies, not from OCR directly.

## Changing it

You need [Rust](https://rustup.rs) with the `wasm32-unknown-unknown` target.

| Folder | What's in it |
| --- | --- |
| `content` | Books, flashcards, formulae and written questions, as plain text |
| `src` | Question types in `src/questions`, the calculator in `src/calc`, and progress |
| `web` | The phone and browser app |
| `win` | The Windows program, which shows the same app in its own window |

After a change:

```
cargo test
cd web
cargo test
cd ..
sh web/build.sh
cd win
cargo test
cargo build --release
```

Then copy `win/target/release/revision.exe` over `Revision.exe`.
