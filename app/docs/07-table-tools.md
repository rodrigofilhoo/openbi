# Aba Table tools (`tableTools`, contextual)

Origem: `desktop.min.js:175552 gT("tableTools") - visible when modelSelection contains a Table`

Fluxo geral: botão na ribbon (WebView2) → RibbonActor registra o handler → serviço JS → (quando precisa) `host.invokeCsFunc` → serviço .NET → motor.

## Grupo Structure (`tableStructureSection`)

#### E `tableName`

- **Tipo de controle:** ComboBox — dica: "Name your table."
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindComboBoxFreeForm`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindComboBoxFreeForm("tableName", isEnabled, execute)`
- **Ponte / pseudocódigo:** modelAuthoringService.apply({changes:[...]}) (300 ms debounce in ModelingRibbonActorBase.applyModelChanges) -> host.invokeCsFunc("ModelAuthoringHostService", "ModelAuthoringApply", change)
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply -> ModelAuthoringRoutingService.RouteAsync -> RouteToLocalModel -> modelingHost.RouteToLocalModel(SchemaChangeRoutingHost)
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** new name text
- **Muda no estado:** entityRename {schema, before, after}
- **Sai:** renamed table everywhere

## Grupo Calendars (`calendarsSection`)

#### Mark as date table `markAsDateTable`

- **Tipo de controle:** Button
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindButton("markAsDateTable", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** ModelingRibbonActorBase -> calculationService / dateTableService -> applySchemaChangesWithIsNewFlag -> modelAuthoring.apply({changes}) -> host.invokeCsFunc("ModelAuthoringHostService", "ModelAuthoringApply", change)
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply -> ModelAuthoringRoutingService.RouteAsync -> RouteToLocalModel -> modelingHost.RouteToLocalModel
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** selected table + date column
- **Muda no estado:** marks the table as date table (DataCategory Time + key column)
- **Sai:** Mark as date table dialog

#### Calendar options `calendarOptions`

- **Tipo de controle:** Button
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindButton("calendarOptions", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** ModelingRibbonActorBase -> calculationService / dateTableService -> applySchemaChangesWithIsNewFlag -> modelAuthoring.apply({changes}) -> host.invokeCsFunc("ModelAuthoringHostService", "ModelAuthoringApply", change)
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply -> ModelAuthoringRoutingService.RouteAsync -> RouteToLocalModel -> modelingHost.RouteToLocalModel
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** selected table
- **Muda no estado:** custom calendar definitions on the table
- **Sai:** Calendar options dialog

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

## Grupo Calculations (`calculationsSection`)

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

#### New table `newCalcTable`

- **Tipo de controle:** Button — dica: "Write a DAX expression to create a new table."
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindButton("newCalcTable", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** ModelingRibbonActorBase -> calculationService / dateTableService -> applySchemaChangesWithIsNewFlag -> modelAuthoring.apply({changes}) -> host.invokeCsFunc("ModelAuthoringHostService", "ModelAuthoringApply", change)
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply -> ModelAuthoringRoutingService.RouteAsync -> RouteToLocalModel -> modelingHost.RouteToLocalModel
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** nothing selected needed
- **Muda no estado:** newCalculatedTableCreated {entity="Table" made unique, expression:""}
- **Sai:** formula bar opens on the new table

