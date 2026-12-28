# Architecture

## Overview

One Rust executable embeds the interface, icon and dictionaries at compile time. Tao owns the event loop. Wry delivers serialized UI events to the Rust controller through interprocess communication (IPC). The controller dispatches typed messages, keeps the current edits separate from saved preferences and sends JSON updates to the view. The platform abstraction lets tests replace native operations with test doubles.

The generator first computes feasible word counts and letter totals. Generation and checking share the same options and dictionary. A background worker creates batches while the event loop handles window events. Preferences and diagnostic logs use local files. There is no database or application server.

## Application Architecture

```mermaid
flowchart LR
  subgraph UI["ui/"]
    H[index.html] --- J[app.js]
    H --- C[theme.css]
  end
  subgraph SRC["src/"]
    M[main.rs] --> D[desktop.rs]
    D --> G[generator.rs]
    G --> O[options.rs]
    G --> W[dictionary.rs]
    G --> Y[syllables.rs]
    D --> S[storage.rs]
    D --> L[diagnostics.rs]
    L --> F[failure.rs]
  end
  subgraph AS["assets/"]
    I[Icon.png]
    Lists[English.gz and Popular.txt]
  end
  M --> H
  M --> I
  M --> GTK[ui/gtk.css]
  J <-->|Messages and updates| D
  W --> Lists
  P[packaging/build-releases.sh] --> B[Cargo and build.rs]
  B --> M
  T[scripts/coverage.py] --> B
```

## Information Architecture Diagram

```mermaid
flowchart TD
  subgraph UI["ui/index.html"]
    Main[Main page] --> Nav[Menu bar]
    Nav --> File[File menu] --> Exit[Exit]
    Nav --> Help[Help menu]
    Help --> About[About dialog] --> Links[Version, license, website and OK]
    Help --> Support[Documentation and log folder]
    Main --> Header[Dark mode and reset]
    Main --> Settings[Password settings]
    Settings --> Rules[Style, six ranges, positions, symbols and count]
    Settings --> Generate[Generate Passwords]
    Main --> Results[Generated passwords] --> Batch[Output, summary, Clear and Copy all]
    Main --> Check[Check a password] --> Input[Masked entry and Check]
    Main --> Footer[Validation messages and status]
    Main --> Error[Error dialog]
    Help -->|RustRover test| Error
    Error --> Context[Steps, expected result and frequency]
    Error --> Report[Details, copy and save]
    Error --> Actions[GitHub, log file, log folder and OK]
  end
  subgraph OS["Native dialogs"]
    Save[Save Error Report] --> Path[File name, Save and Cancel]
    Startup[Startup error] --> Close[OK]
  end
  Report --> Save
  Init[src/main.rs] --> Main
  Init -->|Startup fails| Startup
```

## Entity Binding Diagram

```mermaid
flowchart LR
  subgraph Rust["src/"]
    Preferences --> Options
    Options --> Limits
    Options --> Style
    Options --> Position
    Desktop --> Output[Output string]
    Desktop --> Message
    Failure --> Diagnostics
  end
  subgraph UI["ui/"]
    Theme[Dark mode]
    Fields[Count and valid symbols]
    Ranges[Minimum and maximum inputs]
    Selects[Word style and position lists]
    Results[Password text and summary]
    Candidate[Check a password]
    Dialog[Error report and answers]
    About[About version]
  end
  Preferences --> Theme
  Options --> Fields
  Limits --> Ranges
  Style --> Selects
  Position --> Selects
  Output --> Results
  Candidate -->|Check| Message
  Fields -->|Edit| Message
  Diagnostics --> Dialog
  Dialog -->|CopyReport or SaveReport| Message
  Desktop --> About
```

## Start and restore preferences

```mermaid
flowchart LR
  subgraph A["assets/"]
    Words[Bundled lists]
  end
  subgraph R["src/"]
    Load[Load dictionary] --> Open[Build window and WebView]
    Read[Read settings.json] --> Valid{Feasible?}
    Valid -->|Yes| Apply[Use saved preferences]
    Valid -->|No or missing| Default[Use defaults]
  end
  subgraph U["ui/"]
    Ready[Send Ready]
    Restore[Restore fields and theme]
  end
  Words --> Load
  Open --> Ready --> Read
  Apply --> Restore
  Default --> Restore
```

## Generate a batch

```mermaid
flowchart TD
  subgraph U["ui/"]
    Edit[Send edits] --> Validate[Validate form on Generate]
    Show[Display batch or validation message]
  end
  subgraph R["src/"]
    Plan{Feasible plan?} -->|Yes| Worker[Start worker with cloned options]
    Worker --> Select[Pick word count and letter total]
    Select --> Letters[Build words or shuffle letters]
    Letters --> Insert[Insert digits and symbols at allowed gaps]
    Insert --> More{More passwords?}
    More -->|Yes| Select
    More -->|No| Post[Post Generated to event loop]
  end
  Validate -->|Valid| Plan
  Validate -->|Invalid| Show
  Plan -->|No| Show
  Post --> Show
```

## Build Readable Nonsense

```mermaid
flowchart LR
  subgraph R["src/"]
    Size[Reserve space for remaining words] --> Build[Build 3 to 16 letters from syllables]
    Build --> Known{Dictionary match?}
    Known -->|Yes| Build
    Known -->|No| Append[Capitalize and append]
  end
  subgraph A["assets/"]
    Lists[English.gz and Popular.txt]
  end
  Lists -->|Combined index| Known
```

## Check a password

```mermaid
flowchart LR
  subgraph U["ui/"]
    Input[Validate form and masked entry]
    Status[Display first failure or match]
  end
  subgraph R["src/"]
    Rules[Validate options] --> Counts[Check length and character counts]
    Counts --> Gaps[Check positions]
    Gaps --> Style[Verify word boundaries and selected style]
    Rules & Counts & Gaps & Style -->|Failure| Reject[Return reason]
  end
  Input --> Rules
  Reject --> Status
  Style -->|Pass| Status
```

## Save preferences on exit

```mermaid
flowchart TD
  subgraph U["ui/"]
    Exit[File menu Exit]
    Error[Show error and dismiss]
  end
  subgraph R["src/"]
    Close{Are current options valid?}
    Close -->|Yes| Current[Use current options]
    Close -->|No| Previous[Keep last accepted options]
    Current & Previous --> Write[Save options and theme via temporary file]
    Write -->|Success| End[Exit]
  end
  Exit --> Close
  Write -->|Failure| Error --> End
```

## Review and save errors

```mermaid
flowchart LR
  subgraph R["src/"]
    Capture[Capture failure] --> Details[Collect diagnostic context]
    Save[Ask for file path] -->|Path selected| Write[Write Markdown]
    Open[Open GitHub issue chooser]
  end
  subgraph U["ui/"]
    Review[Add answers and review details] --> Action{Action}
  end
  Details --> Review
  Action -->|Save| Save
  Action -->|Report issue| Open
  Action -->|Copy| Clipboard[src/desktop.rs clipboard]
```
