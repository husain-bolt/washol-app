# Washol: prayer times you can see while you work

I wanted to plan my work so I could pray on time, so I built a small desktop app that keeps the next prayer in view.
Washol shows a live countdown in the Mac menu bar and above the Windows taskbar. One click opens the full day.

| | |
| --- | --- |
| **Role** | Founder and product engineer: product strategy, UX direction, delivery with AI coding agents |
| **Timeline** | December 2026 to now. First commit on 19 December, Mac and Windows betas on 24 December |
| **Users** | Indonesian-speaking Muslims who spend long hours at a laptop |
| **Platform** | macOS 14+ on Apple Silicon, Windows 11 x64, in Indonesian |
| **Stack** | Tauri 2, Rust, React 19, TypeScript, native AppKit (Mac) and Win32 (Windows), GSAP for the landing page |
| **Status** | In beta. Version 0.1.5 on Mac and Windows. No public launch or user research yet |

## Highlights

- **Two platforms in six days:** from the first commit of a Mac-only app to beta installers for Mac and Windows.
- **Small downloads:** 3.3 MB for Mac and 2.3 MB for Windows.
- **Accuracy measured in the open:** 915 prayer times compared with a published timetable. The gaps are documented, and
  the landing page mentions the largest one.
- **Useful without location access:** people can choose from 25 cities across Indonesia's three time zones.
- **Checked on every build:** the build stops if the logo, colours or contrast drift from the design system. Another 38
  automated tests cover schedules, installation and design rules.

## The problem

Most people already have prayer times on their phone. The difficult moment happens on another screen:

- **Starting a task:** "Can I finish one more section before Asr?"
- **Planning an afternoon:** "If this meeting takes an hour, when can I get ready for Dhuhr?"
- **Working from another city:** "Are these times right for where I am now?"

**The goal:** answer the first question at a glance, on the screen the person is already looking at, so they can choose a
good moment to stop.

## Product principles

1. **Help people prepare.** The time left matters more than the clock time.
2. **Leave the decision to the person.** Washol informs. It never scores, ranks or shames anyone's worship.
3. **Be open about the schedule.** Always show the city, and label an estimate as an estimate.
4. **Show nothing rather than something wrong.** An expired time is hidden until the app can refresh it.

## Key decisions

### 1. Putting the answer where people already look

**Insight.** A schedule inside an app still has to be opened. The decision to keep working or stop takes a second.

**Decision.** Make the countdown the product, and the full schedule the second step. It sits in the menu bar on Mac. On
Windows it floats above the taskbar, and people can drag it to a place that suits them.

**Outcome.** The next prayer and the time left stay visible while the panel is closed. On Windows, the chosen position is
kept after a restart and stays on screen when a monitor is unplugged.

### 2. Rebuilding early to reach Windows

**Insight.** The first version was written in Swift and could only run on a Mac. Washol also stays open all day next to
heavier work apps, so it should take as little of people's memory as possible.

**Decision.** I tried a Flutter shell, then chose Tauri on the same day because I wanted the lighter option. Tauri uses
the web view already built into the computer. One Rust schedule engine and one React panel serve both platforms. Native code handles the parts people expect to feel native, such as the menu bar, reminders and
the Windows indicator.

**Trade-off.** Reminders and opening at login work on Mac only for now. The download section lists what each platform has.

**Outcome.** The new version replaced the Swift app two days after its first commit. The old code is archived, with a
migration path that prevents double reminders. With the panel closed, the Mac app uses about 77 MB of memory, measured
once on one Mac on 26 December and including its web view helpers.

### 3. Measuring accuracy before fixing it

**Insight.** Eight sample cities looked close: 26 of 40 times matched exactly and most others were a minute off. One stood out: Maghrib in Bandung was five
minutes early.

**Decision.** I widened the check before changing the formula, to 183 combinations of city and date and 915 prayer times.

| Prayer | Early | Exact | Late |
| --- | ---: | ---: | ---: |
| Fajr | 0 | 162 | 21 |
| Dhuhr | 183 | 0 | 0 |
| Asr | 15 | 168 | 0 |
| Maghrib | 79 | 104 | 0 |
| Isha | 29 | 151 | 3 |

**What it showed.** The obvious fix was wrong. Adding five minutes to Maghrib in Bandung would have made 40 of 59 days a
minute late.

**Outcome.** I stopped tuning the formula and set a different direction: use the times published by Indonesia's Ministry
of Religious Affairs, matched by region and date.

### 4. Being honest while the official data is pending

**Insight.** People plan worship around these times. A confident wrong answer costs more trust than a clear label.

**Decision.** The app is ready to use official times, but access to the data still needs approval. Until then, every time
is marked "Perkiraan" (estimate). The two sources are never mixed within a day, and an unclear location such as
"Bandung", which can mean the city or the regency, falls back to the estimate.

**Trade-off.** Official times will ship inside the app. They work offline and keep the access key off people's
computers, but new data needs a new version.

**Outcome.** The import, region matching and day changes are built and tested with sample data. The current beta still
uses estimates.

### 5. Finding a voice that does not preach

**Insight.** A reminder about prayer can easily sound like a judgement.

**Decision.** Washol speaks like a colleague at the next desk. "Asr in 12 minutes. Still time to tidy your notes" fits.
"Don't let work make you forget again!" does not. Discipline scores and worship rankings are deliberately postponed.

**Outcome.** A written brand strategy now guides the app, the landing page and feature choices. New ideas face one
question: which habit of worship does this make easier to keep?

### 6. Making consistency automatic

**Insight.** Several AI agents work on this project. Each can produce something reasonable that does not quite match.

**Decision.** Turn the design system into a source that generates the colours for the app, the native code and the
documentation. Every agent reads the same rules, and the build checks the result.

**Outcome.** A retyped logo or a wrong brand colour fails the build and names the part to fix. Text contrast is checked
at 4.5:1 in light and dark themes.

## How I work

- **Spec before build.** Requirements are written as testable scenarios, including failures such as a denied location, a
  damaged settings file or a computer waking from sleep.
- **AI as a delivery team.** I direct nine specialised roles, including product, design, front end, back end and review.
  They write most of the code. I own the problem, the priorities, the trade-offs and the final approval.
- **Evidence before opinion.** Measurements, sources and open questions are recorded next to the decision they support.
- **One source of truth.** A glossary, a decision record, a design system and a brand guide keep the work consistent.

## What I learned

- **A small sample can suggest the wrong fix.** Eight cities pointed to a five-minute correction. 183 comparisons ruled
  it out.
- **Test what people will install.** The Windows checks moved to a freshly installed copy, so they cover the real app.
- **Saying what is missing is part of the product.** Clear limits make the rest easier to believe.

**Next:** approval for the official schedule data, tests on a physical Windows 11 computer, Apple notarisation, and a
first round with five target users. A Quran reader with Indonesian translation is the longer-term idea.

## Product history

Every release or milestone, with the problem it solved or the value it added.

### 1. A Mac app for one person's need (19–20 December)

| Date | Release | Problem solved or value added |
| --- | --- | --- |
| 19 Dec | First version in Swift: countdown, daily schedule, reminders, Touch Bar | Keeps the next prayer visible while working |
| 19 Dec | Three logo directions, then Fajar v2 | Gives the product a face: a sunrise over an open Quran |
| 19–20 Dec | On and off switch for reminders | Lets people silence Washol without opening system settings |
| 20 Dec | Specialised AI agent roles | Gives each piece of work a clear owner and an independent review |

### 2. One product for two platforms (20–22 December)

| Date | Release | Problem solved or value added |
| --- | --- | --- |
| 20 Dec | Flutter trial | Explored a shared Mac and Windows app; set aside for a lighter option |
| 20 Dec | Design system | Sets one standard for colour, type, spacing and wording |
| 20 Dec | Rebuild in Tauri | Opens the way to Windows with a shared schedule engine |
| 20 Dec | Choice of 25 cities, light and dark themes | Works without location access and follows the computer's theme |
| 20–21 Dec | Location refresh after sleep and time zone changes | Keeps the schedule right when people travel |
| 21 Dec | Tauri becomes the main app, Swift archived | Leaves one version to maintain |
| 21 Dec | Automated Windows installer | Produces a Windows build without a Windows computer |
| 21 Dec | Steadier Touch Bar indicator | Keeps the next prayer visible when switching apps |
| 21 Dec | Windows location and countdown above the taskbar | Brings the core idea to Windows |
| 22 Dec | Windows indicator matched to Mac | Makes both versions feel like one product |
| 22 Dec | Draggable indicator with saved position | Keeps it out of the way of other work |

### 3. Trust in the schedule (22–23 December)

| Date | Release | Problem solved or value added |
| --- | --- | --- |
| 22 Dec | Brand strategy and product story | Defines who Washol helps and how it speaks |
| 22 Dec | First comparison in eight cities | Reveals the five-minute gap in Bandung |
| 22 Dec | Recovery from failed updates and damaged settings | Hides expired times and asks for a city when unsure |
| 22 Dec | Audit of 915 prayer times | Rules out a fixed correction |
| 22–23 Dec | Support for official times and "Perkiraan" labels | Prepares for official data and makes estimates obvious |
| 23 Dec | Windows checks on a fresh installation | Tests the app people will install |

### 4. A front door and a beta (22–26 December)

| Date | Release | Problem solved or value added |
| --- | --- | --- |
| 22 Dec | Landing page with a working demo | Lets visitors try the idea before downloading |
| 23 Dec | Clearer demo controls and a running clock | Shows how the countdown and schedule work together |
| 24 Dec | Beta 0.1.3 for Mac and Windows | Gives both platforms an installer |
| 24–25 Dec | Dawn-to-dusk opening scene | Tells the story of a working day, with a still version for people who prefer less motion |
| 25 Dec | One place to install and update on Mac | Prevents duplicate copies |
| 25 Dec | Logo in the menu bar, Mac beta 0.1.4 | Makes the countdown recognisable |
| 26 Dec | Visual identity manual and new wordmark, Mac beta 0.1.5 | Keeps the logo consistent everywhere |
| 26 Dec | Windows beta 0.1.5 | Brings both platforms to the same version |
| 26 Dec | Shared rules for all AI agents, automatic design checks | Catches brand and contrast mistakes before release |
