# Aba Optimize (`optimize`)

Origem: `desktop.min.js:186502 gT("optimize") (feature switch optimizeTabRibbon)`

Fluxo geral: botão na ribbon (WebView2) → RibbonActor registra o handler → serviço JS → (quando precisa) `host.invokeCsFunc` → serviço .NET → motor.

## Grupo Queries (`optimizeQueriesGroup`)

#### Pause visuals `togglePauseQueryVisuals`

- **Tipo de controle:** ToggleButton — dica: "Pause visual queries to make multiple edits fast, without waiting for visuals to load."
- **Handler na UI (JS):** `OptimizeRibbonActor` via `bindToggleButton`
- **Registro (pseudocódigo):** `OptimizeRibbonActor.bindToggleButton("togglePauseQueryVisuals", isEnabled, execute)`
- **Ponte / pseudocódigo:** pauseQueriesService.canPauseQueries(...)
- **Camada .NET:** ReportViewSettingsHostService persists report settings (inferred)
- **Motor real:** Report query pipeline (DAX queries sent from visuals to the local AS engine)
- **Entra:** toggle
- **Muda no estado:** pauses sending visual queries to the engine
- **Sai:** visuals stop/restart querying

#### Refresh visuals `refreshVisuals`

- **Tipo de controle:** Button — dica: "Get the latest data with a one-time refresh, even when visuals queries are paused."
- **Handler na UI (JS):** `OptimizeRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `OptimizeRibbonActor.bindButton("refreshVisuals", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** pauseQueriesService.refreshVisuals(...)
- **Camada .NET:** ReportViewSettingsHostService persists report settings (inferred)
- **Motor real:** Report query pipeline (DAX queries sent from visuals to the local AS engine)
- **Entra:** none
- **Muda no estado:** re-runs the DAX queries of all visuals on the page
- **Sai:** updated visuals

## Grupo Report (`optimizationPresetGroup`)

#### Query reduction `optimizationPresetsPerformance`

- **Tipo de controle:** ToggleButton — dica: "This preset turns off cross-highlighting and cross-filtering and adds an Apply button to filters. Usually best for DirectQuery connections."
- **Handler na UI (JS):** `OptimizeRibbonActor` via `bindToggleButton`
- **Registro (pseudocódigo):** `OptimizeRibbonActor.bindToggleButton("optimizationPresetsPerformance", isEnabled, execute)`
- **Ponte / pseudocódigo:** optimizeQuerySettingsService.setOptimizationPreset(...)
- **Camada .NET:** ReportViewSettingsHostService persists report settings (inferred)
- **Motor real:** Report query pipeline (DAX queries sent from visuals to the local AS engine)
- **Entra:** preset
- **Muda no estado:** query reduction settings of the report
- **Sai:** fewer/more queries on interaction

#### Interactivity `optimizationPresetsInteractivity`

- **Tipo de controle:** ToggleButton — dica: "This preset allows cross-highlighting and cross-filtering, as well as real-time slicer selections. Usually best for import mode."
- **Handler na UI (JS):** `OptimizeRibbonActor` via `bindToggleButton`
- **Registro (pseudocódigo):** `OptimizeRibbonActor.bindToggleButton("optimizationPresetsInteractivity", isEnabled, execute)`
- **Ponte / pseudocódigo:** optimizeQuerySettingsService.setOptimizationPreset(...)
- **Camada .NET:** ReportViewSettingsHostService persists report settings (inferred)
- **Motor real:** Report query pipeline (DAX queries sent from visuals to the local AS engine)
- **Entra:** preset
- **Muda no estado:** query reduction settings of the report
- **Sai:** fewer/more queries on interaction

#### Customize `optimizationPresetsCustomize`

- **Tipo de controle:** ToggleButton — dica: "Adjust report settings on your own."
- **Handler na UI (JS):** `OptimizeRibbonActor` via `bindToggleButton`
- **Registro (pseudocódigo):** `OptimizeRibbonActor.bindToggleButton("optimizationPresetsCustomize", isEnabled, execute)`
- **Ponte / pseudocódigo:** optimizeQuerySettingsService.setOptimizationPreset(...)
- **Camada .NET:** ReportViewSettingsHostService persists report settings (inferred)
- **Motor real:** Report query pipeline (DAX queries sent from visuals to the local AS engine)
- **Entra:** preset
- **Muda no estado:** query reduction settings of the report
- **Sai:** fewer/more queries on interaction

## Grupo Review (`reviewGroup`)

#### Performance analyzer `performanceAnalyzerPane`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `PanesRibbonActor:`
- **Ponte / pseudocódigo:** PanesRibbonActor: bindToggleButton(..., () => paneVisibilityService.togglePaneVisibility(PerformanceAnalyzer))
- **Camada .NET:** none (the pane records DAX query timings from AS)
- **Motor real:** UI only (ribbon/pane state in the WebView2 host) + query timing from AS
- **Entra:** toggle
- **Muda no estado:** pane visibility; when recording, query timings are captured
- **Sai:** performance analyzer pane

## Grupo Apply (`applyGroup`)

#### Apply all slicers button `insertApplyAllSlicersButton`

- **Tipo de controle:** Button — dica: "Apply all slicers button"
- **Handler na UI (JS):** `OptimizeRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `OptimizeRibbonActor.bindButton("insertApplyAllSlicersButton", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** ExploreCanvasRibbonActor -> report view settings / layout service
- **Camada .NET:** ReportViewSettingsHostService (inferred)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** button kind
- **Muda no estado:** new action button / navigator visual container
- **Sai:** button on canvas

