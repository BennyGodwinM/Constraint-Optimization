# Start from an aircraft class

**Question.** I only know the payload, range and field lengths. Can I get a first design?

`acd classes` lists the presets and `acd new` writes a project from one, scaled to your numbers.

```{literalinclude} /_generated/short/classes.txt
:language: text
```

```console
acd new --class trainer --payload "400 kg" --range "500 nmi" --name "My trainer" --out my-trainer.toml
acd run my-trainer.toml
```

```{literalinclude} /_generated/short/my-trainer.txt
:language: text
```

**Reading it.** The file is a complete project: drag polar, engine, masses, a mission whose cruise legs are scaled to 500 nmi, and
the class's performance requirements. Every value is an **editable starting point**, labelled in the file's comments as *read*
from a book or as a *placeholder* (`acd classes --sources` prints the notes). In the app, pick the same preset
under **New from class**. See [Aircraft-class presets](../../requirements-library.md).
