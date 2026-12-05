# Aba Data / Drill (`visualDataDrill`, contextual)

Origem: `desktop.min.js:186642 gT("visualDataDrill") - visible when a visual is selected`

Fluxo geral: botão na ribbon (WebView2) → RibbonActor registra o handler → serviço JS → (quando precisa) `host.invokeCsFunc` → serviço .NET → motor.

## Grupo Show (`showVisualDataGroup`)

#### Visual table `seeVisualData`

- **Tipo de controle:** ToggleButton — dica: "See the data in a visual as a table."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindToggleButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindToggleButton("seeVisualData", isEnabled, execute)`
- **Ponte / pseudocódigo:** ExploreCanvasRibbonActor.bindToggleButton("seeVisualData") - enabled when one visual can show data; toggles the visual See data mode
- **Camada .NET:** none
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers) -> DAX query to AS for the data table
- **Entra:** selected visual
- **Muda no estado:** visual visibility mode = see data
- **Sai:** table of the data under the visual

#### Data point table `drillToDetails`

- **Tipo de controle:** ToggleButton — dica: "See a table of the data used to calculate a single data point."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindToggleButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindToggleButton("drillToDetails", isEnabled, execute)`
- **Ponte / pseudocódigo:** drill/analytics service on the selected visual container
- **Camada .NET:** none
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers) -> new DAX query to AS
- **Entra:** selected visual
- **Muda no estado:** visual drill state / analytics objects
- **Sai:** visual re-queries the engine

## Grupo Interactions (`drillInteractionsGroup`)

#### Drilling filters other visuals `drillFiltersOtherVisuals`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `bindComboBox`
- **Ponte / pseudocódigo:** bindComboBox -> visualAuthoring.setDrillFilterOtherVisualsSetting(choice)
- **Camada .NET:** none
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** This visual / Other visuals
- **Muda no estado:** visual container drillFilterOtherVisuals flag
- **Sai:** drill behaviour

## Grupo Drill actions (`drillActionsGroup`)

#### Switch to next level `switchToNextLevel`

- **Tipo de controle:** Button — dica: "Switch the horizontal axis to show the next level in the hierarchy."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("switchToNextLevel", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** drill/analytics service on the selected visual container
- **Camada .NET:** none
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers) -> new DAX query to AS
- **Entra:** selected visual
- **Muda no estado:** visual drill state / analytics objects
- **Sai:** visual re-queries the engine

#### Expand next level `expandNextLevel`

- **Tipo de controle:** Button — dica: "Expand the horizontal axis to show the current level and the next level in the hierarchy at the same time."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("expandNextLevel", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** drill/analytics service on the selected visual container
- **Camada .NET:** none
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers) -> new DAX query to AS
- **Entra:** selected visual
- **Muda no estado:** visual drill state / analytics objects
- **Sai:** visual re-queries the engine

#### Drill up `drillUp`

- **Tipo de controle:** Button — dica: "Select a data point to drill up a level in the hierarchy."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("drillUp", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** drill/analytics service on the selected visual container
- **Camada .NET:** none
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers) -> new DAX query to AS
- **Entra:** selected visual
- **Muda no estado:** visual drill state / analytics objects
- **Sai:** visual re-queries the engine

#### Drill down `drillDown`

- **Tipo de controle:** ToggleButton — dica: "Select a data point to drill down a level in the hierarchy."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindToggleButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindToggleButton("drillDown", isEnabled, execute)`
- **Ponte / pseudocódigo:** drill/analytics service on the selected visual container
- **Camada .NET:** none
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers) -> new DAX query to AS
- **Entra:** selected visual
- **Muda no estado:** visual drill state / analytics objects
- **Sai:** visual re-queries the engine

#### Drill through `drillthrough`

- **Tipo de controle:** ToggleButton — dica: "Select a data point to see a page with more information about it."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindToggleButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindToggleButton("drillthrough", isEnabled, execute)`
- **Ponte / pseudocódigo:** drill/analytics service on the selected visual container
- **Camada .NET:** none
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers) -> new DAX query to AS
- **Entra:** selected visual
- **Muda no estado:** visual drill state / analytics objects
- **Sai:** visual re-queries the engine

## Grupo Data groups (`visualDataGroupsGroup`)

#### New data group `visualDataGroupNew`

- **Tipo de controle:** Button — dica: "Create a group to highlight the selected values in the visual."
- **Handler na UI (JS):** `VisualDataGroupingRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `VisualDataGroupingRibbonActor.bindButton("visualDataGroupNew", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** VisualDataGroupingRibbonActor -> groupAuthoringClient.visualGroup()
- **Camada .NET:** GroupAuthoringHostService
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe) (group = calculated grouping column)
- **Entra:** selected data points
- **Muda no estado:** new group column in the model
- **Sai:** Groups dialog

#### Edit data groups `visualDataGroupEdit`

- **Tipo de controle:** Button — dica: "Make changes to the selected group."
- **Handler na UI (JS):** `VisualDataGroupingRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `VisualDataGroupingRibbonActor.bindButton("visualDataGroupEdit", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** VisualDataGroupingRibbonActor -> groupAuthoringClient.visualEditGroups()
- **Camada .NET:** GroupAuthoringHostService
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** existing group
- **Muda no estado:** group column definition updated
- **Sai:** Groups dialog

## Grupo AI (`aiGroup`)

#### Find anomalies `findAnomalies`

- **Tipo de controle:** Button — dica: "Find anomalies from your report"
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("findAnomalies", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.nOA, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** selected visual
- **Muda no estado:** visual drill state / analytics objects
- **Sai:** visual re-queries the engine

#### Forecast `forecast`

- **Tipo de controle:** Button — dica: "Forecast your report"
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("forecast", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.g30, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** selected visual
- **Muda no estado:** visual drill state / analytics objects
- **Sai:** visual re-queries the engine

