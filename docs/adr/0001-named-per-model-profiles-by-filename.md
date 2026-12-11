# Named per-model profiles are keyed by filename

Per-model profiles store a complete ServerConfig snapshot per model, with one active profile at a time and an immutable Default profile seeded from the existing single config. We decided to key profiles by model filename and store them in the existing configs/<basename>.json file upgraded to a wrapper, because moving a model file between folders should keep its settings, even though two files with the same name in different folders then share one profile set.

## Considered Options

- Path-keyed identity (hash of the full path): separates same-name models in different folders, as ticket 04 proposed, but settings do not follow a model file moved to another folder. Rejected for this reason.
- A separate configs/<basename>.profiles.json file: keeps the legacy file pristine as a seed, but leaves two files of truth per model. Rejected in favour of upgrading the existing file in place.
- One file per profile, or one global file for all models: rejected because rename, delete, and the active pointer become harder than a single wrapper file per filename.

## Consequences

- Ticket 04 (config keyed by full path) is superseded and wontfix.
- Moving a model file to another folder keeps its profiles; renaming the file does not.
- If no legacy basename config exists, the sidecar <model_path>.llama.json of the first model loaded with that filename seeds the shared Default, preserving the previous load precedence (basename config first, sidecar only when the basename config is missing or unreadable).
- A corrupt profiles file falls back to Default in memory and is backed up to .bak before its first overwrite.
- Deleting or unlinking a model in the app does not delete its profiles file.
