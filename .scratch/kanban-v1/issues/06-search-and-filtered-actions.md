# 06: Search and actions while filtered

**What to build:** Filter the board by substring matches in titles and descriptions without the search or its clearing changing saved contents or manual ordering. While filtered, allow task details, editing, confirmed deletion, and moves between columns, but disable reordering. Explicit edits, deletions, and moves still update stored data. Covers AC04 in [the spec](../spec.md).

**Blocked by:** 02: Task details, editing, and confirmed deletion; 03: Moving tasks between columns and manual ordering.

**Status:** ready-for-agent

- [ ] Use / to start searching and display tasks whose titles or descriptions contain the search text. Do not interpret the search text as regex or SQL wildcard operations.
- [ ] Searching and clearing the search must not themselves change saved contents or manual ordering. Clearing the search returns to the original list.
- [ ] Disable J/K reordering while filtered, but allow task details, editing, confirmed deletion, and moves between columns.
- [ ] If a saved edit no longer matches the search, remove the task only from the displayed list, not from storage. Do not accidentally act on another task when there are no matches.
- [ ] Verify title matches, description matches, literal characters, clearing the search, and all operations while filtered in the real TUI. Also compare data and ordering after restart, and record the results in Comments.
