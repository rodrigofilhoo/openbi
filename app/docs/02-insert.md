# Aba Insert (`insert`)

Origem: `desktop.min.js:186213 gT("insert")`

Fluxo geral: botão na ribbon (WebView2) → RibbonActor registra o handler → serviço JS → (quando precisa) `host.invokeCsFunc` → serviço .NET → motor.

## Grupo Pages (`insertPagesGroup`)

#### New page `insertNewPage`

- **Tipo de controle:** FlyoutMenu — dica: "Add a page to your report."
- **Ponte / pseudocódigo:** Menu container (FlyoutAnchor/SplitButton): opens the items below; each item has its own handler
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** visual type
- **Muda no estado:** new visual container of that type on the current page
- **Sai:** visual on canvas

##### Blank page `insertBlankPage`

- **Tipo de controle:** Button — dica: "Add a blank page to your report."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertBlankPage", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.WI8, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** none
- **Muda no estado:** new section (page) in the report
- **Sai:** new page tab

##### Duplicate page `insertDuplicatePage`

- **Tipo de controle:** Button — dica: "Add a copy of this page to your report."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertDuplicatePage", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.pkh, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** current page
- **Muda no estado:** copy of the current section with its visuals
- **Sai:** duplicated page

## Grupo Visuals (`insertVisualsGroup`)

#### New visual `insertVisual`

- **Tipo de controle:** Button — dica: "Add a visual to your report."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertVisual", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.bYR, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** none (default visual type)
- **Muda no estado:** new visual container on the current page
- **Sai:** empty visual on canvas

#### More visuals `insertMoreVisuals`

- **Tipo de controle:** SplitButton — dica: "Add Power BI visuals from AppSource or from your files."
- **Ponte / pseudocódigo:** Menu container (FlyoutAnchor/SplitButton): opens the items below; each item has its own handler
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** visual type
- **Muda no estado:** new visual container of that type on the current page
- **Sai:** visual on canvas

##### From AppSource `insertVisualAppSource`

- **Tipo de controle:** Button — dica: "Import a Power BI visual from AppSource."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertVisualAppSource", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.h0G, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** visual type
- **Muda no estado:** new visual container of that type on the current page
- **Sai:** visual on canvas

##### From my files `insertVisualFromFile`

- **Tipo de controle:** Button — dica: "Import a Power BI visual from your files."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertVisualFromFile", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.YPY, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** .pbiviz file
- **Muda no estado:** custom visual package added to report resources
- **Sai:** new visual in the Visualizations pane

## Grupo AI visuals (`insertAIVisualsGroup`)

#### Q&A `insertQnA`

- **Tipo de controle:** Button — dica: "Ask questions about your data in natural language to create new visuals."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertQnA", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.vxP, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** visual type
- **Muda no estado:** new visual container of that type on the current page
- **Sai:** visual on canvas

#### Key influencers `insertKeyDrivers`

- **Tipo de controle:** Button — dica: "Add a key influencers visual to your report."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertKeyDrivers", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.bYR, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** visual type
- **Muda no estado:** new visual container of that type on the current page
- **Sai:** visual on canvas

#### Decomposition tree `insertDecompositionTree`

- **Tipo de controle:** Button — dica: "Add a decomposition tree visual to your report."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertDecompositionTree", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.bYR, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** visual type
- **Muda no estado:** new visual container of that type on the current page
- **Sai:** visual on canvas

#### insertSmartNarratives `insertSmartNarratives`

- **Tipo de controle:** Button — dica: "Add an auto-generated written summary of your data to this report."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertSmartNarratives", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.bYR, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** visual type
- **Muda no estado:** new visual container of that type on the current page
- **Sai:** visual on canvas

## Grupo Power Platform (`insertPowerPlatformGroup`)

#### Paginated report `insertRdlVisual`

- **Tipo de controle:** Button — dica: "Embed a Paginated Report visual in your report. Both reports will update in real-time as changes (like cross-highlighting or filter selections) are made."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertRdlVisual", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.bYR, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** visual type
- **Muda no estado:** new visual container of that type on the current page
- **Sai:** visual on canvas

#### Power Apps `insertPowerApps`

- **Tipo de controle:** Button — dica: "Embed a Power App into your report so people can use the app without leaving Power BI"
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertPowerApps", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.bYR, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** visual type
- **Muda no estado:** new visual container of that type on the current page
- **Sai:** visual on canvas

#### Power Automate `insertPowerAutomate`

- **Tipo de controle:** Button — dica: "Create a Power Automate button to trigger automated tasks without leaving Power BI"
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertPowerAutomate", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.bYR, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** visual type
- **Muda no estado:** new visual container of that type on the current page
- **Sai:** visual on canvas

## Grupo Elements (`insertElementsGroup`)

#### Text box `insertTextbox`

- **Tipo de controle:** Button — dica: "Add a text box to your report."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertTextbox", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.ji8, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** none
- **Muda no estado:** new textbox visual container
- **Sai:** textbox on canvas

#### Buttons `insertButtons`

- **Tipo de controle:** FlyoutMenu — dica: "Add a button to your report."
- **Ponte / pseudocódigo:** Menu container (FlyoutAnchor/SplitButton): opens the items below; each item has its own handler
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** visual type
- **Muda no estado:** new visual container of that type on the current page
- **Sai:** visual on canvas

##### Blank `insertBlankButton`

- **Tipo de controle:** Button
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertBlankButton", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.x1, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** button kind
- **Muda no estado:** new action button / navigator visual container
- **Sai:** button on canvas

##### Left arrow `insertLeftArrow`

- **Tipo de controle:** Button
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertLeftArrow", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.x1, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** button kind
- **Muda no estado:** new action button / navigator visual container
- **Sai:** button on canvas

##### Right arrow `insertRightArrow`

- **Tipo de controle:** Button
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertRightArrow", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.x1, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** button kind
- **Muda no estado:** new action button / navigator visual container
- **Sai:** button on canvas

##### Reset `insertResetButton`

- **Tipo de controle:** Button
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertResetButton", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.x1, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** button kind
- **Muda no estado:** new action button / navigator visual container
- **Sai:** button on canvas

##### Back `insertBackButton`

- **Tipo de controle:** Button
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertBackButton", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.x1, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** button kind
- **Muda no estado:** new action button / navigator visual container
- **Sai:** button on canvas

##### Information `insertInfoButton`

- **Tipo de controle:** Button
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertInfoButton", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.x1, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** button kind
- **Muda no estado:** new action button / navigator visual container
- **Sai:** button on canvas

##### Help `insertHelpButton`

- **Tipo de controle:** Button
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertHelpButton", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.x1, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** button kind
- **Muda no estado:** new action button / navigator visual container
- **Sai:** button on canvas

##### Q&A `insertQnAButton`

- **Tipo de controle:** Button
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertQnAButton", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.x1, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** button kind
- **Muda no estado:** new action button / navigator visual container
- **Sai:** button on canvas

##### Bookmark `insertBookmarkButton`

- **Tipo de controle:** Button
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertBookmarkButton", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.x1, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** button kind
- **Muda no estado:** new action button / navigator visual container
- **Sai:** button on canvas

##### Apply all slicers `insertApplyAllSlicers`

- **Tipo de controle:** Button
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertApplyAllSlicers", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.x1, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** button kind
- **Muda no estado:** new action button / navigator visual container
- **Sai:** button on canvas

##### Clear all slicers `insertClearAllSlicers`

- **Tipo de controle:** Button
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertClearAllSlicers", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.x1, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** button kind
- **Muda no estado:** new action button / navigator visual container
- **Sai:** button on canvas

##### Page navigator `insertPageNavigator`

- **Tipo de controle:** Button — dica: "Add an image to your report."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertPageNavigator", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.AKp, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** button kind
- **Muda no estado:** new action button / navigator visual container
- **Sai:** button on canvas

##### Bookmark navigator `insertBookmarkNavigator`

- **Tipo de controle:** Button — dica: "Add an image to your report."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertBookmarkNavigator", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.AKp, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** button kind
- **Muda no estado:** new action button / navigator visual container
- **Sai:** button on canvas

#### Shapes `insertShapes`

- **Tipo de controle:** FlyoutMenu
- **Ponte / pseudocódigo:** Menu container (FlyoutAnchor/SplitButton): opens the items below; each item has its own handler
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** visual type
- **Muda no estado:** new visual container of that type on the current page
- **Sai:** visual on canvas

##### insertRectangle `insertRectangle`

- **Tipo de controle:** Button
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertRectangle", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.WJP, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** shape type
- **Muda no estado:** new shape visual container on the page
- **Sai:** shape on canvas

##### insertOval `insertOval`

- **Tipo de controle:** Button
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertOval", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.WJP, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** shape type
- **Muda no estado:** new shape visual container on the page
- **Sai:** shape on canvas

##### insertLine `insertLine`

- **Tipo de controle:** Button
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertLine", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.WJP, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** shape type
- **Muda no estado:** new shape visual container on the page
- **Sai:** shape on canvas

##### insertTriangle `insertTriangle`

- **Tipo de controle:** Button
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertTriangle", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.WJP, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** shape type
- **Muda no estado:** new shape visual container on the page
- **Sai:** shape on canvas

##### insertArrow `insertArrow`

- **Tipo de controle:** Button
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertArrow", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.WJP, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** shape type
- **Muda no estado:** new shape visual container on the page
- **Sai:** shape on canvas

#### Image `insertImage`

- **Tipo de controle:** Button — dica: "Add an image to your report."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertImage", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** eventBridge.publishToChannel(_D.bYR, payload) -> report canvas handlers
- **Camada .NET:** none until save (ReportDocumentHostService serializes the report)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** image file chosen by the user
- **Muda no estado:** image visual container; image stored in report resources
- **Sai:** image on canvas

## Grupo Sparklines (`insertSparklinesGroup`)

#### Add a sparkline `insertSparklines`

- **Tipo de controle:** Button — dica: "Sparklines are simple charts you can add to column cells in a table or matrix to easily show trends and make comparisons."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("insertSparklines", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** ExploreCanvasRibbonActor.bindButton("insertSparklines") - enabled for a single selected table/matrix; opens the sparkline dialog
- **Camada .NET:** none
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers) -> DAX query to AS
- **Entra:** selected table/matrix visual + measure + date field
- **Muda no estado:** adds a sparkline to the visual query
- **Sai:** sparkline column in the visual

