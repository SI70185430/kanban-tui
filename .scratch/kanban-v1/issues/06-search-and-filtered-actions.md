# 06: Search and actions while filtered

**What to build (after 1.0):** Filter the board by substring matches in titles and descriptions without the search or its clearing changing saved contents or manual ordering. While filtered, allow task details, editing, confirmed deletion, and moves between columns, but disable reordering. Explicit edits, deletions, and moves still update stored data. AC04 is deferred and does not block lean 1.0 local readiness.

**Blocked by:** 02: Task details, editing, and confirmed deletion; 03: Moving tasks between columns and manual ordering.

**Status:** ready-for-agent

- [ ] Use / to start searching and display tasks whose titles or descriptions contain the search text. Do not interpret the search text as regex or SQL wildcard operations.
- [ ] Searching and clearing the search must not themselves change saved contents or manual ordering. Clearing the search returns to the original list.
- [ ] Disable manual reordering while filtered, but allow task details, editing, confirmed deletion, and moves between columns. Define the filtered move controls when implementing this future feature; normal 1.0 moves use m preview, not J/K.
- [ ] If a saved edit no longer matches the search, remove the task only from the displayed list, not from storage. Do not accidentally act on another task when there are no matches.
- [ ] Verify title matches, description matches, literal characters, clearing the search, and all operations while filtered in the real TUI. Also compare data and ordering after restart, and record the results in Comments.

## Comments

### Approved lean 1.0 scope cutoff

- Search and filtered actions are deferred until after 1.0. The unchecked criteria remain future requirements, not verification evidence; status is unchanged.
