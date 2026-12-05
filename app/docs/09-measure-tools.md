# Aba Measure tools (`measureTools`, contextual)

Origem: `desktop.min.js:175738 gT("measureTools") - visible when modelSelection contains a Measure`

Fluxo geral: botão na ribbon (WebView2) → RibbonActor registra o handler → serviço JS → (quando precisa) `host.invokeCsFunc` → serviço .NET → motor.

## Grupo Structure (`measureStructureSection`)

#### E `measureName`

- **Tipo de controle:** ComboBox — dica: "Name your measure."
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindComboBoxFreeForm`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindComboBoxFreeForm("measureName", isEnabled, execute)`
- **Ponte / pseudocódigo:** modelAuthoringService.apply({changes:[...]}) (300 ms debounce in ModelingRibbonActorBase.applyModelChanges) -> host.invokeCsFunc("ModelAuthoringHostService", "ModelAuthoringApply", change)
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply -> ModelAuthoringRoutingService.RouteAsync -> RouteToLocalModel -> modelingHost.RouteToLocalModel(SchemaChangeRoutingHost)
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** new name text
- **Muda no estado:** propertyRename on the measure
- **Sai:** renamed measure

#### H `measureHomeTable`

- **Tipo de controle:** ComboBox — dica: "Select a table your measure should be stored in."
- **Handler na UI (JS):** `ModelingRibbonActorBase`
- **Ponte / pseudocódigo:** ModelingRibbonActorBase.bindMeasureHomeTableComboBox -> setMeasureHomeTable -> calculationService.moveMeasure([{measureMove}]) -> modelAuthoring.apply
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** destination table
- **Muda no estado:** measureMove {schema, destination, property, source} via calculationService.moveMeasure
- **Sai:** measure appears under the new table

## Grupo Formatting (`dataFormattingSection`)

#### F `dataFormat`

- **Tipo de controle:** ComboBox — dica: "Choose how the values in this column are displayed (this doesn't impact how they're stored). Formats marked with an asterisk (*) are locale-aware. To customize, edit your format string locale in report settings."
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindComboBox`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindComboBox("dataFormat", isEnabled, execute)`
- **Ponte / pseudocódigo:** modelAuthoringService.apply({changes:[...]}) (300 ms debounce in ModelingRibbonActorBase.applyModelChanges) -> host.invokeCsFunc("ModelAuthoringHostService", "ModelAuthoringApply", change)
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply -> ModelAuthoringRoutingService.RouteAsync -> RouteToLocalModel -> modelingHost.RouteToLocalModel(SchemaChangeRoutingHost)
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** format key (General, Currency, Date...)
- **Muda no estado:** setFormatInfo / setDateTimeFormatInfo on column or measure
- **Sai:** new display format

#### Currency `dataFormatCurrency`

- **Tipo de controle:** SplitButton — dica: "Display the values in this column as currency."
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindSplitButton`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindSplitButton("dataFormatCurrency", isEnabled, execute)`
- **Ponte / pseudocódigo:** modelAuthoringService.apply({changes:[...]}) (300 ms debounce in ModelingRibbonActorBase.applyModelChanges) -> host.invokeCsFunc("ModelAuthoringHostService", "ModelAuthoringApply", change)
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply -> ModelAuthoringRoutingService.RouteAsync -> RouteToLocalModel -> modelingHost.RouteToLocalModel(SchemaChangeRoutingHost)
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** currency culture/symbol
- **Muda no estado:** setCurrencyFormatInfo {culture, currencySymbol, patterns, format}
- **Sai:** currency format + recent list

#### Percentage `dataFormatPercent`

- **Tipo de controle:** ToggleButton — dica: "Display the values in this column in percentages."
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindToggleButton`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindToggleButton("dataFormatPercent", isEnabled, execute)`
- **Ponte / pseudocódigo:** modelAuthoringService.apply({changes:[...]}) (300 ms debounce in ModelingRibbonActorBase.applyModelChanges) -> host.invokeCsFunc("ModelAuthoringHostService", "ModelAuthoringApply", change)
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply -> ModelAuthoringRoutingService.RouteAsync -> RouteToLocalModel -> modelingHost.RouteToLocalModel(SchemaChangeRoutingHost)
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** toggle
- **Muda no estado:** format string switched to percentage
- **Sai:** formatted values

#### Comma style `dataFormatComma`

- **Tipo de controle:** ToggleButton — dica: "Display the values in this column with commas as a thousands separator."
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindToggleButton`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindToggleButton("dataFormatComma", isEnabled, execute)`
- **Ponte / pseudocódigo:** modelAuthoringService.apply({changes:[...]}) (300 ms debounce in ModelingRibbonActorBase.applyModelChanges) -> host.invokeCsFunc("ModelAuthoringHostService", "ModelAuthoringApply", change)
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply -> ModelAuthoringRoutingService.RouteAsync -> RouteToLocalModel -> modelingHost.RouteToLocalModel(SchemaChangeRoutingHost)
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** toggle
- **Muda no estado:** thousands separator flag in format info
- **Sai:** formatted values

#### dataFormatDecimalDigits `dataFormatDecimalDigits`

- **Tipo de controle:** SpinButton
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindSpinButton`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindSpinButton("dataFormatDecimalDigits", isEnabled, execute)`
- **Ponte / pseudocódigo:** modelAuthoringService.apply({changes:[...]}) (300 ms debounce in ModelingRibbonActorBase.applyModelChanges) -> host.invokeCsFunc("ModelAuthoringHostService", "ModelAuthoringApply", change)
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply -> ModelAuthoringRoutingService.RouteAsync -> RouteToLocalModel -> modelingHost.RouteToLocalModel(SchemaChangeRoutingHost)
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** number of decimals (spin button)
- **Muda no estado:** decimal places in format info
- **Sai:** formatted values

## Grupo Properties (`measureDataPropertiesSection`)

#### C `dataCategory`

- **Tipo de controle:** ComboBox — dica: "Sort one column by the contents of another. Select the column to be sorted and the column you'd like to sort it by."
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindComboBox`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindComboBox("dataCategory", isEnabled, execute)`
- **Ponte / pseudocódigo:** modelAuthoringService.apply({changes:[...]}) (300 ms debounce in ModelingRibbonActorBase.applyModelChanges) -> host.invokeCsFunc("ModelAuthoringHostService", "ModelAuthoringApply", change)
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply -> ModelAuthoringRoutingService.RouteAsync -> RouteToLocalModel -> modelingHost.RouteToLocalModel(SchemaChangeRoutingHost)
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** category (Address, City, Web URL...)
- **Muda no estado:** setDataCategory on the column
- **Sai:** map/link behaviour in visuals

## Grupo Calculations (`calculationsMeasureSection`)

#### New measure `newMeasure`

- **Tipo de controle:** Button — dica: "Write a DAX expression that calculates a value from your data."
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindButton("newMeasure", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** ModelingRibbonActorBase -> calculationService / dateTableService -> applySchemaChangesWithIsNewFlag -> modelAuthoring.apply({changes}) -> host.invokeCsFunc("ModelAuthoringHostService", "ModelAuthoringApply", change)
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply -> ModelAuthoringRoutingService.RouteAsync -> RouteToLocalModel -> modelingHost.RouteToLocalModel
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** selected (or first visible) table
- **Muda no estado:** newMeasureCreated {entity, name="Measure" made unique, expression:"", dataType: WholeNumber} applied to the model
- **Sai:** formula bar opens on the new measure

#### Quick measure `newQuickMeasure`

- **Tipo de controle:** Button — dica: "Choose from a list of common calculations and add the results to the selected table."
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindButton("newQuickMeasure", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** quickMeasureService.addQuickMeasure(schema, table) -> Quick measure pane builds DAX -> modelAuthoring.apply
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** selected table + chosen calculation/fields
- **Muda no estado:** generated DAX measure added to the model
- **Sai:** Quick measure pane

