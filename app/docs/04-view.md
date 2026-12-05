# Aba View (`view`)

Origem: `desktop.min.js:186444 gT("view")`

Fluxo geral: botão na ribbon (WebView2) → RibbonActor registra o handler → serviço JS → (quando precisa) `host.invokeCsFunc` → serviço .NET → motor.

## Grupo Themes (`themesGroup`)

#### Themes gallery `themeGalleryPreview`

- **Tipo de controle:** Control — dica: "Import a report theme from your files."
- **Handler na UI (JS):** `registerExecutionHandler`
- **Ponte / pseudocódigo:** registerExecutionHandler("themeGalleryPreview") -> handleGalleryExecution: built-in or org theme -> eventBridge.publishToChannel(applyTheme, {themeJson})
- **Camada .NET:** DesktopOrgThemesHostService (org themes)
- **Motor real:** Report theme (theme JSON in report resources)
- **Entra:** chosen theme
- **Muda no estado:** report theme replaced
- **Sai:** restyled visuals

#### Browse for themes `browseForThemes`

- **Tipo de controle:** Button — dica: "Import a report theme from your files."
- **Handler na UI (JS):** `ExplorationThemeRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExplorationThemeRibbonActor.bindButton("browseForThemes", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** ExplorationThemeRibbonActor -> eventBridge.publishToChannel(theme channel) / ExplorationThemeRibbonActorHostService
- **Camada .NET:** ExplorationThemeRibbonActorHostService (file pick / online gallery)
- **Motor real:** Report theme (theme JSON stored in the report resource package)
- **Entra:** theme JSON file
- **Muda no estado:** report theme replaced
- **Sai:** restyled report

#### Download current theme `saveCurrentTheme`

- **Tipo de controle:** Button — dica: "Download current theme"
- **Handler na UI (JS):** `ExplorationThemeRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExplorationThemeRibbonActor.bindButton("saveCurrentTheme", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** ExplorationThemeRibbonActor -> eventBridge.publishToChannel(theme channel) / ExplorationThemeRibbonActorHostService
- **Camada .NET:** ExplorationThemeRibbonActorHostService (file pick / online gallery)
- **Motor real:** Report theme (theme JSON stored in the report resource package)
- **Entra:** current theme
- **Muda no estado:** none
- **Sai:** theme JSON file on disk

#### Theme gallery `onlineThemeGallery`

- **Tipo de controle:** Button — dica: "View report themes created by the community."
- **Handler na UI (JS):** `ExplorationThemeRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExplorationThemeRibbonActor.bindButton("onlineThemeGallery", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** ExplorationThemeRibbonActor -> eventBridge.publishToChannel(theme channel) / ExplorationThemeRibbonActorHostService
- **Camada .NET:** ExplorationThemeRibbonActorHostService (file pick / online gallery)
- **Motor real:** Report theme (theme JSON stored in the report resource package)
- **Entra:** none
- **Muda no estado:** none
- **Sai:** web gallery opens

#### Export theme schema `exportThemeSchema`

- **Tipo de controle:** Button — dica: "Learn more about how to create a report theme."
- **Handler na UI (JS):** `ExplorationThemeRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExplorationThemeRibbonActor.bindButton("exportThemeSchema", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** ExplorationThemeRibbonActor -> eventBridge.publishToChannel(theme channel) / ExplorationThemeRibbonActorHostService
- **Camada .NET:** ExplorationThemeRibbonActorHostService (file pick / online gallery)
- **Motor real:** Report theme (theme JSON stored in the report resource package)
- **Entra:** none
- **Muda no estado:** none
- **Sai:** theme JSON schema file

#### How to create a theme `themeLearnMore`

- **Tipo de controle:** Button — dica: "Learn more about how to create a report theme."
- **Handler na UI (JS):** `ExplorationThemeRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExplorationThemeRibbonActor.bindButton("themeLearnMore", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** ExplorationThemeRibbonActor -> eventBridge.publishToChannel(theme channel) / ExplorationThemeRibbonActorHostService
- **Camada .NET:** ExplorationThemeRibbonActorHostService (file pick / online gallery)
- **Motor real:** Report theme (theme JSON stored in the report resource package)
- **Entra:** none
- **Muda no estado:** none
- **Sai:** web page opens

## Grupo Scale to fit (`pageLayoutGroup`)

#### Page view `pageLayoutFlyout`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `PageLayoutRibbonActor:`
- **Ponte / pseudocódigo:** PageLayoutRibbonActor: Fit to page / Fit to width / Actual size
- **Camada .NET:** none
- **Motor real:** UI only (ribbon/pane state in the WebView2 host)
- **Entra:** choice
- **Muda no estado:** canvas zoom mode (view state)
- **Sai:** canvas redraw

## Grupo Mobile (`mobileGroup`)

#### Mobile layout `phoneLayout`

- **Tipo de controle:** ToggleButton — dica: "Design your report for mobile devices."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindToggleButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindToggleButton("phoneLayout", isEnabled, execute)`
- **Ponte / pseudocódigo:** ExploreCanvasRibbonActor -> report view settings / layout service
- **Camada .NET:** ReportViewSettingsHostService (inferred)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** toggle
- **Muda no estado:** switches canvas to the mobile layout of the page
- **Sai:** mobile layout editor

## Grupo Page options (`pageOptionsGroup`)

#### Gridlines `showGridlines`

- **Tipo de controle:** Control — dica: "Show gridlines to help you manually align objects in your report."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindCheckbox`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindCheckbox("showGridlines", isEnabled, execute)`
- **Ponte / pseudocódigo:** ExploreCanvasRibbonActor -> report view settings / layout service
- **Camada .NET:** ReportViewSettingsHostService (inferred)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** checkbox
- **Muda no estado:** report view setting (gridlines)
- **Sai:** canvas redraw

#### Lock objects `lockObjects`

- **Tipo de controle:** Control — dica: "Lock all objects in place so they stay put while you're giving a presentation or interacting with report elements."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindCheckbox`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindCheckbox("lockObjects", isEnabled, execute)`
- **Ponte / pseudocódigo:** ExploreCanvasRibbonActor -> report view settings / layout service
- **Camada .NET:** ReportViewSettingsHostService (inferred)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** checkbox
- **Muda no estado:** report view setting (lock objects)
- **Sai:** canvas behaviour

#### Snap to grid `snapToGrid`

- **Tipo de controle:** Control — dica: "Automatically align objects in your report."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindCheckbox`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindCheckbox("snapToGrid", isEnabled, execute)`
- **Ponte / pseudocódigo:** ExploreCanvasRibbonActor -> report view settings / layout service
- **Camada .NET:** ReportViewSettingsHostService (inferred)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** checkbox
- **Muda no estado:** report view setting (snap)
- **Sai:** canvas behaviour

## Grupo Show panes (`showPanesGroup`)

#### Filters `filtersPane`

- **Tipo de controle:** ToggleButton — dica: "Show or hide the filter pane while editing. This doesn't affect its visibility for report readers."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor`
- **Ponte / pseudocódigo:** ExploreCanvasRibbonActor.bindFiltersPaneToggleButton -> onExplorationSettingsChanged({filterPaneHiddenInEditMode: !current})
- **Camada .NET:** none until save
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** toggle
- **Muda no estado:** report setting filterPaneHiddenInEditMode
- **Sai:** filters pane shown/hidden

#### Bookmarks `bookmarksPane`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `PanesRibbonActor:`
- **Ponte / pseudocódigo:** PanesRibbonActor: bindToggleButton(controlId, isEnabled, isVisible, () => paneVisibilityService.togglePaneVisibility(pane))
- **Camada .NET:** none
- **Motor real:** UI only (ribbon/pane state in the WebView2 host)
- **Entra:** toggle
- **Muda no estado:** pane visibility (UI state only)
- **Sai:** pane shown/hidden

#### Selection `selectionPane`

- **Tipo de controle:** ToggleButton
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindToggleButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindToggleButton("selectionPane", isEnabled, execute)`
- **Ponte / pseudocódigo:** paneVisibilityService.togglePaneVisibility(pane)
- **Camada .NET:** none
- **Motor real:** UI only (ribbon/pane state in the WebView2 host)
- **Entra:** toggle
- **Muda no estado:** pane visibility (UI state only)
- **Sai:** pane shown/hidden

#### Performance analyzer `performanceAnalyzerPane`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `PanesRibbonActor:`
- **Ponte / pseudocódigo:** PanesRibbonActor: bindToggleButton(..., () => paneVisibilityService.togglePaneVisibility(PerformanceAnalyzer))
- **Camada .NET:** none (the pane records DAX query timings from AS)
- **Motor real:** UI only (ribbon/pane state in the WebView2 host) + query timing from AS
- **Entra:** toggle
- **Muda no estado:** pane visibility; when recording, query timings are captured
- **Sai:** performance analyzer pane

#### Sync slicers `syncSlicersPane`

- **Tipo de controle:** ToggleButton — dica: "Synchronize slicers and control their visibility across pages in your report."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindToggleButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindToggleButton("syncSlicersPane", isEnabled, execute)`
- **Ponte / pseudocódigo:** ExploreCanvasRibbonActor -> report view settings / layout service
- **Camada .NET:** ReportViewSettingsHostService (inferred)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** toggle
- **Muda no estado:** pane visibility (UI state only)
- **Sai:** pane shown/hidden

#### Page visuals `pageVisualsPane`

- **Tipo de controle:** ToggleButton — dica: "Get a list of visuals on the report page and design a mobile layout."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindToggleButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindToggleButton("pageVisualsPane", isEnabled, execute)`
- **Ponte / pseudocódigo:** ExploreCanvasRibbonActor -> report view settings / layout service
- **Camada .NET:** ReportViewSettingsHostService (inferred)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** toggle
- **Muda no estado:** pane visibility (UI state only)
- **Sai:** pane shown/hidden

#### Data `dataPane`

- **Tipo de controle:** ToggleButton — dica: "View the data you can use to create visualizations in your report."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindToggleButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindToggleButton("dataPane", isEnabled, execute)`
- **Ponte / pseudocódigo:** ExploreCanvasRibbonActor -> report view settings / layout service
- **Camada .NET:** ReportViewSettingsHostService (inferred)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** toggle
- **Muda no estado:** pane visibility (UI state only)
- **Sai:** pane shown/hidden

#### Build visual `buildPane`

- **Tipo de controle:** ToggleButton — dica: "Add data and build a visual from the pane manager."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindToggleButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindToggleButton("buildPane", isEnabled, execute)`
- **Ponte / pseudocódigo:** ExploreCanvasRibbonActor -> report view settings / layout service
- **Camada .NET:** ReportViewSettingsHostService (inferred)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** toggle
- **Muda no estado:** pane visibility (UI state only)
- **Sai:** pane shown/hidden

#### Format visual `formatPane`

- **Tipo de controle:** ToggleButton — dica: "Customize the size and style of visuals and other report elements."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindToggleButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindToggleButton("formatPane", isEnabled, execute)`
- **Ponte / pseudocódigo:** paneVisibilityService.togglePaneVisibility(pane)
- **Camada .NET:** none
- **Motor real:** UI only (ribbon/pane state in the WebView2 host)
- **Entra:** toggle
- **Muda no estado:** pane visibility (UI state only)
- **Sai:** pane shown/hidden

