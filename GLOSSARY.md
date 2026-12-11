# Llama Manager

Desktop app for managing llama.cpp backends and .gguf models.

## Language

**Model scan**:
The period when the app reads the model list from disk and combines it into one list before it shows on the Models page.
_Avoid_: Loading — also used for a server loading a model into memory

**Per-model profile**:
A named complete set of server settings saved for one specific model, with one **per-model profile** active at a time; the default per-model profile exists for every model before any are named. Saving writes to the active per-model profile, and creating a new one from the current form values makes it active.
_Avoid_: Profile on its own, preset — the launcher presets (Default, Long context, Fast) are a separate concept
