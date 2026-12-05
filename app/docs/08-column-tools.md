# Aba Column tools (`columnTools`, contextual)

Origem: `desktop.min.js:175611 gT("columnTools") - visible when modelSelection contains a Column`

Fluxo geral: botão na ribbon (WebView2) → RibbonActor registra o handler → serviço JS → (quando precisa) `host.invokeCsFunc` → serviço .NET → motor.

## Grupo Structure (`columnStructureSection`)

#### E `columnName`

- **Tipo de controle:** ComboBox — dica: "Name your column."
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindComboBoxFreeForm`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindComboBoxFreeForm("columnName", isEnabled, execute)`
- **Ponte / pseudocódigo:** modelAuthoringService.apply({changes:[...]}) (300 ms debounce in ModelingRibbonActorBase.applyModelChanges) -> host.invokeCsFunc("ModelAuthoringHostService", "ModelAuthoringApply", change)
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply -> ModelAuthoringRoutingService.RouteAsync -> RouteToLocalModel -> modelingHost.RouteToLocalModel(SchemaChangeRoutingHost)
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** new name text
- **Muda no estado:** propertyRename on the column
- **Sai:** renamed column

#### T `columnDataType`

- **Tipo de controle:** ComboBox — dica: "Set the data type to make sure the data for this field is stored, calculated and visualized properly."
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindComboBox`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindComboBox("columnDataType", isEnabled, execute)`
- **Ponte / pseudocódigo:** modelAuthoringService.apply({changes:[...]}) (300 ms debounce in ModelingRibbonActorBase.applyModelChanges) -> host.invokeCsFunc("ModelAuthoringHostService", "ModelAuthoringApply", change)
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply -> ModelAuthoringRoutingService.RouteAsync -> RouteToLocalModel -> modelingHost.RouteToLocalModel(SchemaChangeRoutingHost)
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** selected data type key
- **Muda no estado:** columnModelingService.setDataType(columns, type) - may trigger re-processing
- **Sai:** converted column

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

## Grupo Properties (`columnDataPropertiesSection`)

#### S `columnDataSummarization`

- **Tipo de controle:** ComboBox — dica: "Set the default way to summarize values in this column (for example, a sum or an average) when it's used in a visual. To change the summarization in a specific visual, go to the Fields tab in the Visualizations pane. Setting it to Don't summarize will show the distinct values for the column."
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindComboBox`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindComboBox("columnDataSummarization", isEnabled, execute)`
- **Ponte / pseudocódigo:** modelAuthoringService.apply({changes:[...]}) (300 ms debounce in ModelingRibbonActorBase.applyModelChanges) -> host.invokeCsFunc("ModelAuthoringHostService", "ModelAuthoringApply", change)
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply -> ModelAuthoringRoutingService.RouteAsync -> RouteToLocalModel -> modelingHost.RouteToLocalModel(SchemaChangeRoutingHost)
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** aggregate function
- **Muda no estado:** setDefaultSummarization {schema, aggregateFunction, modelObject}
- **Sai:** default aggregation in visuals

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

## Grupo Sort (`dataSortSection`)

#### Sort by column `sortByColumn`

- **Tipo de controle:** FlyoutMenu — dica: "Sort one column by the contents of another. Select the column to be sorted and the column you'd like to sort it by."
- **Handler na UI (JS):** `ModelingRibbonActorBase`
- **Ponte / pseudocódigo:** ModelingRibbonActorBase.bindSortByColumnDropdown -> applyModelChanges(sort-by change)
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** another column of the same table
- **Muda no estado:** sort-by-column property (Modeling.SetSortByColumn)
- **Sai:** new sort order in visuals

## Grupo Groups (`dataGroupsSection`)

#### New data group `dataGroupsNew`

- **Tipo de controle:** Button — dica: "Create a new group to combine multiple values into one."
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindButton("dataGroupsNew", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** modelAuthoringService.apply({changes:[...]}) (300 ms debounce in ModelingRibbonActorBase.applyModelChanges) -> host.invokeCsFunc("ModelAuthoringHostService", "ModelAuthoringApply", change)
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply -> ModelAuthoringRoutingService.RouteAsync -> RouteToLocalModel -> modelingHost.RouteToLocalModel(SchemaChangeRoutingHost)
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** selection in the model
- **Muda no estado:** model change applied to the tabular model
- **Sai:** updated model

#### Edit data groups `dataGroupsEdit`

- **Tipo de controle:** Button — dica: "Make changes to the selected group."
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindButton("dataGroupsEdit", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** modelAuthoringService.apply({changes:[...]}) (300 ms debounce in ModelingRibbonActorBase.applyModelChanges) -> host.invokeCsFunc("ModelAuthoringHostService", "ModelAuthoringApply", change)
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply -> ModelAuthoringRoutingService.RouteAsync -> RouteToLocalModel -> modelingHost.RouteToLocalModel(SchemaChangeRoutingHost)
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** selection in the model
- **Muda no estado:** model change applied to the tabular model
- **Sai:** updated model

## Grupo Relationships (`relationshipsSection`)

#### Manage relationships `manageRelationships`

- **Tipo de controle:** Button — dica: "Add, edit, or remove relationships between tables."
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindButton("manageRelationships", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** dialogService.openManageRelationshipsDialog() (Minerva dialog in WebView2); edits are committed with modelAuthoringService.apply -> ModelAuthoringHostService
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply (on OK)
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** model relationships
- **Muda no estado:** creates/edits/deletes relationships (relationship changes)
- **Sai:** Manage relationships dialog

## Grupo Calculations (`calculationsColumnSection`)

#### New column `newCalcColumn`

- **Tipo de controle:** Button — dica: "Write a DAX expression that creates a new column in the selected table and calculates values for each row."
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindButton("newCalcColumn", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** ModelingRibbonActorBase -> calculationService / dateTableService -> applySchemaChangesWithIsNewFlag -> modelAuthoring.apply({changes}) -> host.invokeCsFunc("ModelAuthoringHostService", "ModelAuthoringApply", change)
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply -> ModelAuthoringRoutingService.RouteAsync -> RouteToLocalModel -> modelingHost.RouteToLocalModel
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** exactly one selected table
- **Muda no estado:** newCalculatedColumnCreated {entity, name="Column" made unique}
- **Sai:** formula bar opens on the new column

