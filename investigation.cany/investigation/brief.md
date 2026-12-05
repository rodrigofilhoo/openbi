# Brief

**Question:** How is the Power BI Desktop ribbon (Home, Insert, Modeling, View, Optimize, Help and contextual tabs) built: for each command, its tab/group, the UI and .NET handler, the engine that does the work, and the data in/state change/out?

**Purpose:** Interoperability/learning: document the ribbon architecture per tab, then rebuild a ribbon explorer desktop app in Rust/egui.

**Targets:**
- C:\Program Files\Microsoft Power BI Desktop\bin\PBIDesktop.exe
- C:\Program Files\Microsoft Power BI Desktop\bin\Microsoft.PowerBI.Client.Windows.dll
- C:\Program Files\Microsoft Power BI Desktop\bin\Microsoft.Mashup.*.dll

**Constraints:**
- Prioritise .NET DLLs and JS/WebView2 bundles, not Ghidra on runtime shells
- Nothing is run
- Deliver per-tab docs, Home and Insert first

**Done when:** Per-tab markdown docs in app/docs plus a Rust egui app that browses the ribbon map, builds and passes rebuild_check.
