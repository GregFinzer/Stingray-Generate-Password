# Architecture

## Overview

Stingray Generate Password is a single Rust desktop binary. [main.rs](../../src/main.rs) loads the embedded dictionaries, creates a Tao window and hosts a local HTML document in Wry. The UI uses the operating system's web engine. Generation and checking work offline. There is no web server or database.

- **Event-driven controller.** [app.js](../../ui/app.js) posts JSON actions through Wry. Serde decodes the tagged `Message` enum. Tao delivers each message to [Desktop](../../src/desktop.rs), which owns current edits, accepted preferences, output and busy state. Responses call JavaScript's `receive`.
- **Platform adapter.** The `Platform` trait isolates native clipboard, window, external links, file dialogs and event delivery. Tests substitute a fake implementation.
- **Constraint planning.** [Options](../../src/options.rs) validates ranges. [Generator](../../src/generator.rs) enumerates feasible word counts and letter totals before sampling. [Dictionary](../../src/dictionary.rs) groups words by length and precomputes reachable totals. [Syllables](../../src/syllables.rs) supplies pronounceable candidates.
- **Background worker.** Generation clones the options and shares the read-only dictionary through `Arc`. A worker posts `Generated` back to the event loop. Checking runs synchronously and returns the first mismatch.
- **Persistence and diagnostics.** [Storage](../../src/storage.rs) validates saved settings and replaces the JSON file through a temporary file. [Diagnostics](../../src/diagnostics.rs) records activity and builds reports. [Failure](../../src/failure.rs) captures error locations and stack traces.

## Application Architecture

The boxes inside the package represent modules and embedded resources. Only the Cargo binary ships as an application. Solid arrows show dependencies or data delivery. Dotted arrows show build inputs.

```mermaid
flowchart TB
  Build["build.rs"] -.-> Main
  Assets["assets / icon and word lists"] -.-> Main
  Assets -.-> Dict
  subgraph Package["stingray-generate-password / Cargo binary"]
    Main["main.rs / startup and event loop"] --> Desk["desktop.rs / Desktop"]
    Main --> View["ui / HTML, CSS and JavaScript"]
    View -->|JSON actions| Main
    Desk -->|receive| View
    Desk --> Gen["generator.rs"]
    Desk --> Store["storage.rs"]
    Store --> Gen
    Gen --> Rules["options.rs"]
    Gen --> Dict["dictionary.rs"]
    Dict --> Rules
    Gen --> Syl["syllables.rs"]
    Desk --> Log["diagnostics.rs"]
    Log --> Fail["failure.rs"]
    Desk --> Native["Native / Platform"]
  end
  Main --> Host["Tao and Wry"]
  Native --> Host
  Native --> OS["Clipboard, file picker and URL handler"]
  Store --> Files["Local files"]
  Log --> Files
```

## Information Architecture

[The embedded page](../../ui/index.html) contains two modal dialogs. External destinations open through the system handler. RustRover detection adds one Help command.

```mermaid
flowchart TD
  Page["Main window / index.html"] --> Nav["Menu bar"]
  Nav --> File["File / Exit"]
  Nav --> Help["Help / Help, View Log Files"]
  Help --> About["About dialog"]
  About --> Links["Version, License, Website, OK"]
  Help --> Test["Test Error Dialog / RustRover only"]
  Page --> Header["Header / title, Dark mode, Reset settings"]
  Page --> Form["Password settings"]
  Form --> Style["Word style"]
  Form --> Limits["Minimum and maximum / length, numbers, specials, uppercase, lowercase, words"]
  Form --> Placement["Number position and special character position"]
  Form --> Symbols["Valid special characters"]
  Form --> Batch["Passwords to generate and Generate Passwords"]
  Page --> Results["Generated passwords / read-only list, count, Clear, Copy all"]
  Page --> Check["Check a password / masked input and Check"]
  Page --> Footer["Validation list and status"]
  Page --> ErrorBox["Error dialog"]
  Test --> ErrorBox
  ErrorBox --> Notes["Operation, steps, expectation and reproducibility"]
  ErrorBox --> Preview["Show or hide details and report preview"]
  ErrorBox --> Share["Copy, save and open GitHub issue form"]
  ErrorBox --> Logs["View Log File and Open Log Folder"]
  ErrorBox --> Close["Notice and OK"]
```

## Entity Relationship Diagram

These are form and runtime models. Only `Preferences` goes into `settings.json`. `Desktop` keeps a separate copy of edits so an invalid form cannot overwrite accepted options on exit. The UI exchanges lowercase limits as a pair. The [disk format](../../README.md#settings-files) splits them into two numbers.

```mermaid
erDiagram
    DESKTOP ||--|| PREFERENCES : retains
    DESKTOP ||--|| OPTIONS : edits
    PREFERENCES ||--|| OPTIONS : stores
    OPTIONS ||--|{ LIMITS : defines
    GENERATOR }o--|| OPTIONS : borrows
    GENERATOR }o--|| DICTIONARY : queries
    GENERATOR ||--|{ PLAN : selects
    DESKTOP ||--|| FORM : updates
    FORM ||--o| REPORT : displays
    DESKTOP {
        bool busy
        string output
    }
    PREFERENCES {
        bool dark
    }
    OPTIONS {
        Style style
        string symbols
        Position number_position
        Position special_position
        int count
    }
    LIMITS {
        int minimum
        int maximum
    }
    PLAN {
        int words
        list totals
    }
    DICTIONARY {
        list english
        list popular
        matrix possible
    }
    FORM {
        string candidate
        string output
        string status
        list validation
    }
    REPORT {
        string operation
        string doing
        string expected
        string frequency
        string markdown
    }
```

## Feature flows

Each sequence groups the embedded page and the Rust modules within the same application boundary. Separate boxes identify external services. The Rust participant includes the Tao event loop and controller.

### 1. Start and restore preferences

```mermaid
sequenceDiagram
    box Stingray Generate Password
        participant U as Embedded UI
        participant R as Rust controller
        participant S as Storage
    end
    R->>R: Load dictionary and create window
    R->>U: Load embedded page
    U->>R: Ready
    R->>S: Read settings.json and validate
    alt Missing file
     S-->>R: Defaults
    else Invalid file
     S-->>R: Load error
     R-->>U: Restore defaults and show report
    else Valid file
     S-->>R: Preferences
    end
    R-->>U: Supply version, options and theme
```

### 2. Edit rules and validate fields

```mermaid
sequenceDiagram
    box Stingray Generate Password
        participant U as Embedded UI
        participant R as Rust controller
        participant S as Options
    end
    U->>U: Update Words availability and filter numeric input
    U->>R: Edit with current options
    R->>R: Replace working copy
    U->>U: Validate on Generate or Check
    alt Invalid fields
     U->>U: Highlight inputs and list errors
    else Valid fields
     U->>R: Generate or Check
     R->>S: Validate ranges and character set
     S-->>R: Valid settings or error
    end
```

### 3. Plan a feasible password

```mermaid
sequenceDiagram
    box Stingray Generate Password
        participant U as Embedded UI
        participant R as Rust controller
        participant S as Generator
    end
    U->>R: Generate
    R->>S: Construct generator
    S->>S: Reserve space for digits and symbols
    S->>S: Intersect word and case limits
    S->>S: Filter letter totals by style and dictionary
    alt No plan
     S-->>R: Counts cannot fit
     R-->>U: Clear output and explain mismatch
    else Feasible
     S-->>R: Plans with allowed totals
     R->>R: Accept options and record settings
    end
```

### 4. Generate a batch

```mermaid
sequenceDiagram
    box Stingray Generate Password
        participant U as Embedded UI
        participant R as Rust controller
        participant S as Worker thread
    end
    U->>R: Generate and disable form
    R->>R: Validate and mark busy
    R->>S: Start with options and shared dictionary
    loop For each password
     S->>S: Sample plan, letters, digits and symbols
     S->>S: Place characters and append line
    end
    S-->>R: Generated result via event proxy
    R->>R: Clear busy flag
    alt Success
     R-->>U: Output and count
    else Worker failure
     R-->>U: Clear fields and show error report
    end
    U->>U: Enable form
```

### 5. Check a password

```mermaid
sequenceDiagram
    box Stingray Generate Password
        participant U as Embedded UI
        participant R as Rust controller
        participant S as Generator
    end
    U->>R: Check masked input
    R->>S: Construct generator from current edits
    S->>S: Check length and character counts
    S->>S: Check allowed characters and positions
    S->>S: Verify word style unless Unreadable
    alt First mismatch
     S-->>R: Rule error
     R-->>U: Mark candidate and explain
    else All checks pass
     R-->>U: Display match status
    end
```

### 6. Copy results and clear fields

```mermaid
sequenceDiagram
    box Stingray Generate Password
        participant U as Embedded UI
        participant R as Rust controller
        participant S as Native adapter
    end
    box External
        participant X as System clipboard
    end
    U->>R: Copy
    R->>S: Copy complete output
    S->>X: Set clipboard text
    X-->>S: Success or failure
    S-->>R: Copy result
    R-->>U: Confirmation or error dialog
    U->>R: Clear
    R->>R: Empty output
    R-->>U: Clear candidate, output and feedback
```

### 7. Change theme and reset options

```mermaid
sequenceDiagram
    box Stingray Generate Password
        participant U as Embedded UI
        participant R as Rust controller
        participant S as Native window
    end
    U->>U: Toggle dark CSS class
    U->>R: Theme with new flag
    R->>R: Update preference
    R->>S: Set native theme
    U->>R: Reset
    R->>R: Restore default options in both copies
    R-->>U: Restore fields with existing theme
```

### 8. Save preferences and exit

```mermaid
sequenceDiagram
    box Stingray Generate Password
        participant U as Embedded UI
        participant R as Rust controller
        participant S as Storage
    end
    box External
        participant X as File system
    end
    U->>R: Exit
    R->>R: Accept current options only if feasible
    R->>S: Save preferences
    S->>X: Write temporary JSON and sync
    S->>X: Persist at settings path
    alt Save succeeds
     S-->>R: Success
     R->>R: Exit event loop
    else Save fails
     S-->>R: I/O error
     R-->>U: Show report and mark closing
     U->>R: Dismiss
     R->>R: Exit event loop
    end
```

### 9. Open help, license or logs

```mermaid
sequenceDiagram
    box Stingray Generate Password
        participant U as Embedded UI
        participant R as Rust controller
        participant S as Native adapter
    end
    box External
        participant X as System handler
    end
    U->>R: Open selected target
    R->>R: Resolve known URL or local path
    R->>S: Open destination
    S->>X: Launch browser, file manager or editor
    X-->>S: Launch result
    S-->>R: Success or error
    opt Launch failed
     R-->>U: Show failure feedback
    end
```

### 10. Review and share an error report

```mermaid
sequenceDiagram
    box Stingray Generate Password
        participant U as Embedded UI
        participant R as Rust controller
        participant S as Diagnostics
    end
    box External
        participant X as Operating system
    end
    R->>S: Supply operation, failure and settings
    S-->>R: Diagnostic Markdown
    R-->>U: Open error dialog
    U->>U: Add display context and redact descriptions
    U->>U: Preview details
    alt Copy report
     U->>R: CopyReport
     R->>X: Set clipboard text
    else Save report
     U->>R: SaveReport
     R->>X: Choose path and write if confirmed
    else Report issue
     U->>R: Open Issues
     R->>X: Open blank GitHub form
    end
    U->>R: Dismiss
```
