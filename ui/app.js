"use strict";
const byId = id => document.getElementById(id);
const send = (action, data) => window.ipc.postMessage(JSON.stringify({action, data}));
const statusLine = document.querySelector("footer");
const main = document.querySelector("main");
const ranges = {
  length: "Length", numbers: "Numbers", specials: "Special characters",
  uppercase: "Uppercase letters", lowercase: "Lowercase letters", words: "Words"
};

function createFields() {
  for (const [name, label] of Object.entries(ranges)) {
    const row = document.createElement("div");
    row.className = "range";
    row.textContent = label;
    for (const side of ["Minimum", "Maximum"]) {
      if (name === "lowercase" && side === "Maximum") {
        const dash = document.createElement("span");
        dash.textContent = "—";
        row.append(dash);
        continue;
      }
      const input = document.createElement("input");
      input.id = name + side;
      input.inputMode = "numeric";
      input.onbeforeinput = event => {
        if (event.data && /\D/.test(event.data)) event.preventDefault();
      };
      input.oninput = () => {
        // Some paste and composition events cannot be canceled before insertion.
        if (!/\D/.test(input.value)) return;
        const caret = input.value.slice(0, input.selectionStart).replace(/\D/g, "").length;
        input.value = input.value.replace(/\D/g, "");
        input.setSelectionRange(caret, caret);
      };
      input.setAttribute("aria-label", side + " " + label);
      row.append(input);
    }
    byId("ranges").append(row);
  }
  for (const id of ["number_position", "special_position"]) {
    for (const position of ["Center", "Left", "Random", "Right"]) {
      byId(id).add(new Option(position, position));
    }
  }
}

function updateWords() {
  const disabled = byId("style").value === "Unreadable";
  const row = byId("wordsMinimum").parentElement;
  row.classList.toggle("disabled", disabled);
  row.querySelectorAll("input").forEach(input => input.disabled = disabled);
}

function restore({options, dark}) {
  byId("dark").checked = dark;
  document.body.classList.toggle("dark", dark);
  for (const [key, value] of Object.entries(options)) {
    if (Array.isArray(value)) {
      byId(key + "Minimum").value = value[0];
      byId(key + "Maximum").value = value[1];
    } else {
      byId(key === "lowercase" ? "lowercaseMinimum" : key).value = value;
    }
  }
  updateWords();
}

function number(id) {
  const value = byId(id).value;
  // Keep invalid text editable while letting Rust supply the range message.
  return /^\d+$/.test(value) ? Math.min(Number(value), 10001) : 10001;
}

function readOptions() {
  const options = {count: number("count")};
  for (const key of ["style", "symbols", "number_position", "special_position"]) {
    options[key] = byId(key).value;
  }
  for (const key of Object.keys(ranges)) {
    const min = number(key + "Minimum");
    options[key] = key === "lowercase" ? min : [min, number(key + "Maximum")];
  }
  const [min, max] = options.words;
  if (options.style === "Unreadable" && (!min || min > max || max > 1024)) {
    options.words = [2, 3];
  }
  return options;
}

function showOutput(text, summary) {
  byId("output").value = text;
  byId("output").scrollTop = 0;
  byId("summary").textContent = summary;
  byId("copy").disabled = !text;
  main.inert = byId("reset").disabled = false;
}

function receive(message) {
  if (message.preferences) restore(message.preferences);
  if (message.version) byId("version").textContent = document.title + " " + message.version;
  if (message.clear) {
    byId("candidate").value = "";
    showOutput("", "No passwords generated");
    statusLine.textContent = "";
  }
  if (message.invalid) {
    showOutput("", "Check settings");
    statusLine.textContent = message.invalid;
  }
  if (message.output) {
    const count = message.count;
    showOutput(message.output, count === 1 ? "1 password" : count.toLocaleString() + " passwords");
  }
  if (message.status) statusLine.textContent = message.status;
  if (message.notice) byId("notice").textContent = message.notice;
  if (message.report) showReport(message);
}

function bindControls() {
  byId("fields").oninput = () => {
    updateWords();
    send("Edit", readOptions());
  };
  byId("dark").onchange = event => {
    document.body.classList.toggle("dark", event.target.checked);
    send("Theme", event.target.checked);
  };
  byId("generate").onclick = () => {
    main.inert = byId("reset").disabled = true;
    byId("summary").textContent = "Generating…";
    statusLine.textContent = "";
    send("Generate");
  };
  byId("check").onclick = () => send("Check", byId("candidate").value);
  byId("aboutButton").onclick = () => {
    send("About");
    byId("about").showModal();
  };
  document.querySelectorAll("[data-action]").forEach(button => {
    button.onclick = () => send(button.dataset.action);
  });
  document.querySelectorAll("[data-open]").forEach(button => {
    button.onclick = () => send("Open", button.dataset.open);
  });
  document.querySelectorAll(".ok").forEach(button => {
    button.onclick = () => button.closest("dialog").close();
  });
  document.addEventListener("click", event => {
    for (const menu of document.querySelectorAll("details")) {
      if (event.target !== menu.querySelector("summary")) menu.open = false;
    }
  });
  document.addEventListener("keydown", event => {
    if (event.key === "Escape") document.querySelectorAll("details").forEach(menu => menu.open = false);
  });
}

function redact(text) {
  const sensitive = /\b(password|passwd|pwd|secret|token|api[ _-]?key|access[ _-]?token|refresh[ _-]?token|client[ _-]?secret|connection[ _-]?string|authorization|bearer|user[ _-]?(name|id)|server|data source)\b\s*(?:["']?\s*[:=]|\bis\b|\bbearer\b).*|\bbearer\s+.*|(?:[a-z]:\\|\/|\\\\|https?:\/\/).*|\S+@\S+|\b(?:gh[pousr]_|github_pat_|sk-)\S+/gi;
  return text.replace(/~~~/g, "---").replace(sensitive, "[redacted]");
}

function timeZone() {
  try {
    return Intl.DateTimeFormat().resolvedOptions().timeZone || "Unknown";
  } catch {
    return "Unknown";
  }
}

function showReport(message) {
  const dialog = byId("error");
  if (dialog.open) {
    byId("notice").textContent = message.operation + " failed.";
    return;
  }
  byId("operation").textContent = message.operation;
  byId("doing").value = byId("expected").value = byId("notice").textContent = "";
  byId("frequency").selectedIndex = 0;
  byId("report").hidden = true;
  byId("toggle").textContent = "Show Details";
  const details = [
    message.report, "", "## Display and Locale", "~~~text",
    "Active Window: " + (byId("about").open ? "About" : "Main"),
    "Screen resolution: " + screen.width + "x" + screen.height,
    "Display scaling: " + Math.round(devicePixelRatio * 100) + "%",
    "Culture: " + navigator.language,
    "Time Zone: " + timeZone(), "~~~"
  ].join("\n");
  dialog.oninput = () => {
    byId("report").value = [
      "# Application Error Report", "", "## User Description", "~~~text",
      "What were you doing: " + redact(byId("doing").value),
      "What did you expect: " + redact(byId("expected").value),
      "Reproducibility: " + byId("frequency").value, "~~~", "", details
    ].join("\n");
  };
  dialog.oninput();
  dialog.showModal();
}

byId("toggle").onclick = () => {
  const report = byId("report");
  report.hidden = !report.hidden;
  byId("toggle").textContent = report.hidden ? "Show Details" : "Hide Details";
};
byId("error").onclose = () => send("Dismiss");
byId("copyReport").onclick = () => send("CopyReport", byId("report").value);
byId("saveReport").onclick = () => send("SaveReport", byId("report").value);
createFields();
bindControls();
send("Ready");
