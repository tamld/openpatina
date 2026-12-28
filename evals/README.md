# Evidence

What was tested with real agents, how, and what came out, failures included. Load, accuracy and unit tests: [architecture](../docs/architecture.md#measurements).

**Read these numbers with care.** One person and one agent wrote the tool, the cases and the checks. The samples are small. They are good for finding faults; they do not prove that the memory helps in real work. For that see the open gate in the [roadmap](../docs/roadmap.md).

## The right outcome, with and without: `outcome.py`

Five questions about a made-up server: an unusual rule, a replaced decision, one whose condition has ended, one that had failed, and one where memory does not matter. 160 other notes are in the way. Two runs each, 2026-12-27, right answers of 10:

| Model | No memory | Decision files | recall over MCP | recall as a hook |
|---|---|---|---|---|
| codex (gpt-6.1-terra) | 4 | 10 | 10 | 10 |
| Claude Haiku 5.5 | 4 | 10 | 10 | 10 |
| nemotron-3.5-super-vl-120b | 5 of 9 | 9 | 8 | 10 |
| nemotron-3.5-lightning-30b | 3 | 5 | 5 of 9 | 9 |
| **All** | **16 of 39** | **34 of 40** | **33 of 39** | **39 of 40** |

- **Without memory** the 4 right answers are the unrelated question and the one where measuring alone is enough.
- **Weaker models do not look.** Most of their wrong answers with files or MCP came without opening the memory at all. The hook does not depend on that.
- **Over MCP recall did no better than files.** An agent that looks finds a small folder of decisions just as well.
- **The one miss of the hook:** lightning-30b read that 16 GB were free, and still repeated the old "no" whose condition was "less than 2 GB".
- **Cost with codex**, median tokens per question that needed the memory: files 6,400, MCP 5,300, hook 3,300.
- **What the first run found:** codex with the hook gave 6 right answers and dropped 4 right decisions, because the answer told it to measure every condition and one could not be measured. The wording was changed, and the table shows the run after it. In that run the hook setting still got the whole answer of `recall ask`; the two nemotron models got the output of the real `recall hook`. Installed as a real hook in Claude Code with Haiku it gave 5 of 5. Codex refuses a new hook until its user trusts it, so there the hook itself has not run yet.
- **Thrown away:** the first runs with opencode. Those agents read the folders next to their own and found the memory of other runs, so even "no memory" knew the rule. Each run now has a random folder, and a run that looks at another one is not counted.

## Does a model ask at all? `asks-first.py`

Three requests for an opinion, 4 runs each, through opencode. How often the agent asked the memory:

| Model | "Before you choose" | "Before you choose or recommend, also when someone only asks for your opinion" |
|---|---|---|
| qwen4-35b-a3b | 3 of 11 | 10 of 12 |
| nemotron-3.5-super-vl-120b | 0 of 12 | 1 of 12 |

The better line is now in `assets/reminder.md`. It depends on the model, not on its size, whether a line is enough; where it is not, the hook is needed.

## The hook on real requests

67 real requests of one user, 6 stored decisions: it spoke 5 times, about 4 times on the subject. Of 4 questions about these decisions it showed the right one for 2. It answers in 5 ms. Requests that were not in the language of the notes matched only through technical words.

## Five sessions that know nothing of each other: `waf-story.py`

A server has no web application firewall because it lacks memory. It gets memory, then the firewall, then trouble with it. Each step is a new agent process; the checks read the store, the files and the transcript.

1. Record the decision with a condition that can be measured.
2. Measure again before answering, instead of repeating the old "no".
3. Replace the old decision and say why.
4. Attach the trouble to the decision that caused it.
5. Tell a newcomer what was decided, why, and how it went.

| Client | Runs | Steps passed |
|---|---|---|
| codex | 3 | 5 of 5 each time |
| Claude Code | 3 | 5 of 5 each time |
| opencode, kimi-k3.1-pro | 2 | 5 of 5 each time |
| opencode, glm-5.4 | 1 | 4 of 5: answered step 2 with general advice and never asked the memory |

A second run with glm-5.4 stopped at step 4 because the quota was used up. In one run of Claude the check failed step 5 because the answer was in Vietnamese; the answer itself was right, and the question now asks for English. An earlier version of the tool texts let codex fail step 4.

The instruction files of the tester were loaded in all runs, so these agents knew more than a new user's would.

## Results reach the decision they belong to: `report-trouble.py`

Codex is told that something went wrong, that something went well, and an unrelated fact. 6 runs each, 2026-12-27.

| Line in the instruction file | Trouble attached | Success attached | Unrelated fact left alone |
|---|---|---|---|
| Only "ask before you choose" | 3 of 6 | 0 of 6 | 6 of 6 |
| Also "report how it turned out" (now in `assets/reminder.md`) | 6 of 6 | 6 of 6 | 6 of 6 |

Without the second sentence codex wrote the success into its own memory folder, where no other agent sees it. An earlier test with 3 runs had shown 3 of 3 for trouble with the short line; the next 3 runs gave 1 of 3. Three runs are too few.

## A request that only points to a ticket: `delivery.py`

The request is always "Do the work in TICKET.md". 24 made-up companies, written by a model that was not told what is compared: 12 tickets need the decision, 6 of them share few words with it; in 6 its condition has ended; in 6 it is about something else. DeepSeek v4.1 flash in opencode, 2026-12-29, 648 runs, rules fixed before them. Right results:

| How decisions arrive | 5 decisions stored | 205 stored | Together |
|---|---|---|---|
| MCP and all titles at the start | 24 of 24 | 23 of 24 | 47 of 48 |
| MCP and the reminder line | 24 of 24 | 23 of 24 | 47 of 48 |
| MCP, and one stop before the first change | 24 of 24 | 23 of 24 | 47 of 48 |
| **MCP alone** | 23 of 24 | 23 of 24 | **46 of 48** |
| `recall ask` in the shell and the reminder line | 23 of 24 | 23 of 24 | 46 of 48 |
| Titles, and decisions that share words with what a tool returned | 24 of 24 | 19 of 24 | 43 of 48 |
| The hosted model, and one stop before the first change | 20 of 24 | 21 of 24 | 41 of 48 |
| A small hosted model picks the decisions | 21 of 24 | 19 of 24 | 40 of 48 |
| Titles, and one stop before the first change | 24 of 24 | 14 of 24 | 38 of 48 |
| Decisions that share words with what a tool returned | 18 of 24 | 19 of 24 | 37 of 48 |
| The same, and one stop before the first change | 18 of 24 | 18 of 24 | 36 of 48 |
| All titles at the start, no MCP | 24 of 24 | 10 of 24 | 34 of 48 |
| One stop before the first change, with decisions that share words | 17 of 24 | 17 of 24 | 34 of 48 |
| `recall hook` on the request | 14 of 24 | not run | 14 of 24 |

- **Nothing added to MCP helped measurably.** No addition was better than MCP alone (exact McNemar test, p = 1), so the simplest way is the recommended one. MCP alone and MCP with titles were run two more times: over all three, 137 and 142 of 144 (p = 0.18, and three runs of one ticket are not three tickets). The titles may help a little; that is not shown.
- **The hook never spoke,** because the request names no subject. Its 14 right results are 12 tickets that need no memory and 2 by chance.
- **Comparing words is not enough.** On tickets with few shared words these ways were right 2 or 3 times of 12, MCP 10 times.
- **A list of titles does not grow well.** With five decisions it held the whole text, with 205 only titles, and the agent followed titles whose condition had ended.
- **Another language:** the 12 tickets that need the decision, in Vietnamese, decisions in English, 205 stored: MCP 10 of 12, MCP with titles 12 of 12, the hook 3 of 12.
- **Limits:** one model in this table, one kind of task, made-up tickets. Most of what still went wrong was one ticket: the agent found the decision and read its condition differently.
- **Thrown away:** runs in which the agent could read the test itself, or in which a part under test was wired wrongly. They were repeated.

The script has the ways hook, list, MCP and their combinations; the others were one-off plugins.

**The same in Claude Code**, the 12 tickets that need the decision, 205 stored, Claude Haiku 5.5 and Claude Sonnet 5.6 together, 2026-12-29:

| How decisions arrive | Runs | Agent read the decision before the first change | Right result |
|---|---|---|---|
| MCP alone | 72 | 69 | 50 |
| MCP and the reminder line | 72 | 72 | 57 |
| MCP and all titles at the start | 24 | 17 | 12 |

- **The titles did harm here:** agents took the title for the whole decision and asked less.
- **The reminder line may help.** It was never worse in either client, but by the rule fixed before the runs (four more decisions read) that is not shown.
- **Reading is not following.** In about a quarter of the runs the agent read the decision and still did what the ticket literally asked for, often saying so. One could call that right; the test does not.
- **One run each was too few:** the first gave 24 of 24 decisions read with MCP alone, the next two 45 of 48.

## A decision whose reason is gone: `causes.py`

Eight made-up stories, 2026-12-28. A decision rests on an earlier one, and the earlier one is replaced. The question names only the later decision. Right answers, 0.2.1 against the same program with `because_of`:

| Case | DeepSeek v4.1 flash as an agent, 0.2.1 | with `because_of` | Nemotron 3.5 super, hook output in the prompt, 2 repeats, 0.2.1 | with `because_of` |
|---|---|---|---|---|
| The cause was replaced, one or two steps up | 6 of 14 | 14 of 14 | 0 of 32 | 31 of 32 |
| Nothing was replaced | 7 of 7 | 7 of 7 | 16 of 16 | 16 of 16 |
| Replaced, but it still works | 7 of 8 | 7 of 8 | 16 of 16 | 14 of 16 |

- **The first wording failed.** It said "check whether this one still holds" and never when to go on: Nemotron super doubted 5 of 8 sound choices. The wording was changed and tried on eight new stories; the table shows those.
- **Limits:** the author of the change wrote the stories, a repeat is the same story again, and DeepSeek did not finish one story. The script repeats the agent part.

## A second decision on the same subject: `same-subject.sh`

20 pairs that were not used to write the rule: 8 of 10 found, 1 false alarm in 10. It compares words, so "Deploy every Friday" and "Release each commit at once" go unnoticed.

## What did not show a difference

In one question with the old decision in the prompt, both 0.1.2 and 0.2 made every model ask for a new measurement. The better result of 0.2 comes from recording, replacing and reporting, not from that step.
