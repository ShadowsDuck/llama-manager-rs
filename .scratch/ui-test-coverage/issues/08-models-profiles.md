# 08: Models profiles management

**What to build:** Per-model profile management: the seeded profile list with the active one marked and click-to-activate switching, creating a profile through the Save as new profile dialog with name validation and active selection, renaming through its dialog with invalid-name rejection, and deleting through a confirmation dialog that cancels safely and deletes only the confirmed profile.

**Blocked by:** 01 (Persistence test harness), 05 (Models browse, selection, and configuration panel)

**Status:** resolved

- [x] Seeded profiles are listed with the active one marked, and clicking another activates it
- [x] Save as new profile opens a dialog, rejects an invalid name, and creates a profile from the current form values as active
- [x] Rename dialog saves a valid new name and rejects an invalid one
- [x] Delete confirmation cancels safely and deletes only the confirmed profile
