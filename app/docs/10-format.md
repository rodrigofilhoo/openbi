# Aba Format (`visualFormatting`, contextual)

Origem: `desktop.min.js:186551 gT("visualFormatting") - visible when a visual is selected`

Fluxo geral: botão na ribbon (WebView2) → RibbonActor registra o handler → serviço JS → (quando precisa) `host.invokeCsFunc` → serviço .NET → motor.

## Grupo Interactions (`visualInteractionsGroup`)

#### Edit interactions `editVisualInteractions`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `FormattingRibbonActor`
- **Ponte / pseudocódigo:** FormattingRibbonActor.bindEditVisualInteractions -> eventBridge.publishToChannel(toggleInteractionMode)
- **Camada .NET:** none
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** toggle
- **Muda no estado:** interaction edit mode; then per-visual filter/highlight/none settings
- **Sai:** interaction icons on visuals

#### Drilling filters other visuals `drillFiltersOtherVisuals`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `bindComboBox`
- **Ponte / pseudocódigo:** bindComboBox -> visualAuthoring.setDrillFilterOtherVisualsSetting(choice)
- **Camada .NET:** none
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** This visual / Other visuals
- **Muda no estado:** visual container drillFilterOtherVisuals flag
- **Sai:** drill behaviour

## Grupo Arrange (`arrangeGroup`)

#### Bring forward `bringForward`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `FormattingRibbonActor`
- **Ponte / pseudocódigo:** FormattingRibbonActor.bindArrageGroup: bindButton($D.bringForward, anySelection, () => eventBridge.publishToChannel(changeZOrder, {orderMode: Forward|Front|Backward|Back}))
- **Camada .NET:** none until save
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** selected visuals
- **Muda no estado:** x/y/z order of the visual containers
- **Sai:** arranged visuals

#### Bring to front `bringToFront`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `FormattingRibbonActor`
- **Ponte / pseudocódigo:** FormattingRibbonActor.bindArrageGroup: bindButton($D.bringToFront, anySelection, () => eventBridge.publishToChannel(changeZOrder, {orderMode: Forward|Front|Backward|Back}))
- **Camada .NET:** none until save
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** selected visuals
- **Muda no estado:** x/y/z order of the visual containers
- **Sai:** arranged visuals

#### Send backward `sendBackward`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `FormattingRibbonActor`
- **Ponte / pseudocódigo:** FormattingRibbonActor.bindArrageGroup: bindButton($D.sendBackward, anySelection, () => eventBridge.publishToChannel(changeZOrder, {orderMode: Forward|Front|Backward|Back}))
- **Camada .NET:** none until save
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** selected visuals
- **Muda no estado:** x/y/z order of the visual containers
- **Sai:** arranged visuals

#### Send to back `sendToBack`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `FormattingRibbonActor`
- **Ponte / pseudocódigo:** FormattingRibbonActor.bindArrageGroup: bindButton($D.sendToBack, anySelection, () => eventBridge.publishToChannel(changeZOrder, {orderMode: Forward|Front|Backward|Back}))
- **Camada .NET:** none until save
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** selected visuals
- **Muda no estado:** x/y/z order of the visual containers
- **Sai:** arranged visuals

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

#### Align left `alignLeft`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `FormattingRibbonActor`
- **Ponte / pseudocódigo:** FormattingRibbonActor.bindArrageGroup: bindButton($D.alignLeft, enabled when selection (distribute: not 0 and not 2 items), () => eventBridge.publishToChannel(alignVisuals, {alignmentType}))
- **Camada .NET:** none until save
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** selected visuals
- **Muda no estado:** x/y/z order of the visual containers
- **Sai:** arranged visuals

#### Align center `alignCenter`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `FormattingRibbonActor`
- **Ponte / pseudocódigo:** FormattingRibbonActor.bindArrageGroup: bindButton($D.alignCenter, enabled when selection (distribute: not 0 and not 2 items), () => eventBridge.publishToChannel(alignVisuals, {alignmentType}))
- **Camada .NET:** none until save
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** selected visuals
- **Muda no estado:** x/y/z order of the visual containers
- **Sai:** arranged visuals

#### Align right `alignRight`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `FormattingRibbonActor`
- **Ponte / pseudocódigo:** FormattingRibbonActor.bindArrageGroup: bindButton($D.alignRight, enabled when selection (distribute: not 0 and not 2 items), () => eventBridge.publishToChannel(alignVisuals, {alignmentType}))
- **Camada .NET:** none until save
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** selected visuals
- **Muda no estado:** x/y/z order of the visual containers
- **Sai:** arranged visuals

#### Align top `alignTop`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `FormattingRibbonActor`
- **Ponte / pseudocódigo:** FormattingRibbonActor.bindArrageGroup: bindButton($D.alignTop, enabled when selection (distribute: not 0 and not 2 items), () => eventBridge.publishToChannel(alignVisuals, {alignmentType}))
- **Camada .NET:** none until save
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** selected visuals
- **Muda no estado:** x/y/z order of the visual containers
- **Sai:** arranged visuals

#### Align middle `alignMiddle`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `FormattingRibbonActor`
- **Ponte / pseudocódigo:** FormattingRibbonActor.bindArrageGroup: bindButton($D.alignMiddle, enabled when selection (distribute: not 0 and not 2 items), () => eventBridge.publishToChannel(alignVisuals, {alignmentType}))
- **Camada .NET:** none until save
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** selected visuals
- **Muda no estado:** x/y/z order of the visual containers
- **Sai:** arranged visuals

#### Align bottom `alignBottom`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `FormattingRibbonActor`
- **Ponte / pseudocódigo:** FormattingRibbonActor.bindArrageGroup: bindButton($D.alignBottom, enabled when selection (distribute: not 0 and not 2 items), () => eventBridge.publishToChannel(alignVisuals, {alignmentType}))
- **Camada .NET:** none until save
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** selected visuals
- **Muda no estado:** x/y/z order of the visual containers
- **Sai:** arranged visuals

#### Distribute horizontally `distributeHorizontally`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `FormattingRibbonActor`
- **Ponte / pseudocódigo:** FormattingRibbonActor.bindArrageGroup: bindButton($D.distributeHorizontally, enabled when selection (distribute: not 0 and not 2 items), () => eventBridge.publishToChannel(alignVisuals, {alignmentType}))
- **Camada .NET:** none until save
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** selected visuals
- **Muda no estado:** x/y/z order of the visual containers
- **Sai:** arranged visuals

#### Distribute vertically `distributeVertically`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `FormattingRibbonActor`
- **Ponte / pseudocódigo:** FormattingRibbonActor.bindArrageGroup: bindButton($D.distributeVertically, enabled when selection (distribute: not 0 and not 2 items), () => eventBridge.publishToChannel(alignVisuals, {alignmentType}))
- **Camada .NET:** none until save
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** selected visuals
- **Muda no estado:** x/y/z order of the visual containers
- **Sai:** arranged visuals

#### Group `groupVisuals`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `FormattingRibbonActor`
- **Ponte / pseudocódigo:** FormattingRibbonActor.bindArrageGroup: group/ungroup/merge command objects over selectionService + visualContainerGroupAuthoringService
- **Camada .NET:** none until save
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** selected visuals
- **Muda no estado:** visual group container created/removed
- **Sai:** grouped visuals

#### Ungroup `ungroupVisuals`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `FormattingRibbonActor`
- **Ponte / pseudocódigo:** FormattingRibbonActor.bindArrageGroup: group/ungroup/merge command objects over selectionService + visualContainerGroupAuthoringService
- **Camada .NET:** none until save
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** selected visuals
- **Muda no estado:** visual group container created/removed
- **Sai:** grouped visuals

#### Merge groups `mergeVisuals`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `FormattingRibbonActor`
- **Ponte / pseudocódigo:** FormattingRibbonActor.bindArrageGroup: group/ungroup/merge command objects over selectionService + visualContainerGroupAuthoringService
- **Camada .NET:** none until save
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** selected visuals
- **Muda no estado:** visual group container created/removed
- **Sai:** grouped visuals

