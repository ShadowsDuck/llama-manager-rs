# Llama Manager

Desktop app for managing llama.cpp backends and .gguf models.

## Language

**App settings**:
Preferences that apply to the whole app, stored in the **Settings file**: the **Models directory**, **App data directory**, and **Default model**.
_Avoid_: Settings on its own when meaning a **Per-model profile**, preferences

**Settings file**:
The file in the **Bootstrap directory** that stores **App settings**.
_Avoid_: Config file

**Bootstrap directory**:
The fixed folder that holds the **Settings file**. It does not move when the **App data directory** changes.
_Avoid_: Config dir

**App data directory**:
The folder for installed backends, downloads, logs, and **Per-model profiles**. Changing it does not move existing contents.
_Avoid_: Data dir, working path

**Models directory**:
The folder the app scans for .gguf models.
_Avoid_: Models path

**Default model**:
The model pre-selected when the app opens. It is not loaded until the user starts a **Server instance**.
_Avoid_: Startup model, default startup model

**Backend release**:
A published llama.cpp build that the app installs from the Releases page.
_Avoid_: Update, version

**App update**:
A version of Llama Manager RS newer than the running one. It takes effect only after a restart.
_Avoid_: Update on its own (ambiguous with a **Backend release**), release

**Staged update**:
An **App update** that is installed but not yet running; it takes effect on the next launch.
_Avoid_: Pending update

**Model scan**:
The period when the app reads the model list from disk and combines it into one list before it shows on the Models page.
_Avoid_: Loading — also used for a server loading a model into memory

**Per-model profile**:
A named complete set of server settings saved for one specific model, with one **per-model profile** active at a time; the default per-model profile exists for every model before any are named. Saving writes to the active per-model profile, and creating a new one from the current form values makes it active.
_Avoid_: Profile on its own, preset — the launcher presets (Default, Long context, Fast) are a separate concept

**Log line**:
One line of text the app has received and stored for the Console Logs page, stamped with the time the app received it. The received time is not the time the producing process wrote the line.
_Avoid_: Entry, message

**Level**:
How severe a log line is. A subject tag such as `[config]` is a category, not a level.
_Avoid_: Tag on its own

**Category**:
The subject area a log line belongs to, as in the app's `[config]` or `[hw]` lines. Not every log line has a category.
_Avoid_: Level

**Source**:
Where a log line came from: the app itself, or the server instance that produced it.
_Avoid_: Pane

**Server instance**:
One run of `llama-server` started by the app, with its own port. Stopping removes the instance, but its log lines remain on the Console Logs page.
_Avoid_: Runtime (that is the code object, not the concept)
