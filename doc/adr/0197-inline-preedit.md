# ADR-0197: Inline preedit for input methods

- **Status:** Accepted (implemented 2026-12-13)
- **Date:** 2026-12-13
- **Deciders:** the maintainer, with Claude.
- **Extends:** ADR-0052 (the desktop protocol, now version 24), ADR-0195 (overlays and their shadows)
- **Sources:** SDL3's text input (`SDL_EVENT_TEXT_EDITING`: the composition, its cursor `start` and selected `length`; `SDL_EVENT_TEXT_INPUT`: the commit; `SDL_SetTextInputArea`); own design otherwise.

## Context

The host's input method (fcitx5, IBus) reaches PM programs through SDL3: the committed text becomes `WM_CHAR` in each program's codepage, and the caret's area goes to `SDL_SetTextInputArea`, so the candidate window opens beside it. But SDL's `TextEditing` event, the text being composed, was ignored: the user saw nothing until the commit (`doc/TODOs.md`, "Inline preedit").

OS/2's own DBCS editions drew the composition themselves; programs written for them do not expect to see it. So Warpine draws it, and programs see nothing until the commit, as before.

## Decision

1. **The GUI thread keeps the composition** (`gui::preedit::Composition`): the text (at most 256 characters, control characters left out), the composing cursor and the selected segment, clamped to the text, and the focus window it began in. `TextEditing` sets it; an empty text, the commit (`TextInput`), or a move of the focus to another window gives it up.
2. **It is drawn at the focused text control's caret** (`WindowManager::text_input_area`, the area already given to `SDL_SetTextInputArea`): entry fields, MLEs and combo boxes' fields. It is the GUI thread's overlay, shown when no pop-up menu is: the text in the system font (fitted to the caret's line) on an entry field's white, a one-pel underline under it, the selected segment's two pels thick, and the composing cursor as a one-pel bar; drawn in host pixels at a display scale. Unlike a pop-up menu, it casts no shadow (`Overlay::shadow`).
3. **Through the desktop server too:** the server forwards SDL's `TextEditing` to the client with the keyboard as `Input::Compose { text, start, length }` (protocol 24, the text at most 1024 bytes, cut at a character); the client draws it into its overlay as above.
4. **GUI scripts:** `compose STRING` composes the rest of the line (the cursor at its end), `compose` alone gives it up; a later `text` commits.

## Consequences

- What an input method composes shows where it will land, through either desktop.
- **Left:** VIO windows show no composition (their keys go to the VIO session); candidates (`TextEditingCandidates`) stay the input method's own window; the composition does not take the control's own font or colours.
- **Warpine's own (unverified):** the look (colours, underlines, cursor bar), the 256-character and 1024-byte bounds, and the clearing rules (`doc/unverified.md`).
- **Tests:** `gui::preedit`'s tests (the clamped composition, the focus rule, the picture's underlines and cursor at 1 and 2); the protocol and event round trips; the script's `compose`; `gui_an_input_methods_composition_shows_at_the_caret` (golden pictures through the desktop server and the in-process desktop, `pm_preedit_composing` / `pm_preedit_committed`), looked at.
