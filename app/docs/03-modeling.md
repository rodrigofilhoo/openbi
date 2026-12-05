# Aba Modeling (`modeling`)

Origem: `desktop.min.js:186290 gT("modeling")`

Fluxo geral: botão na ribbon (WebView2) → RibbonActor registra o handler → serviço JS → (quando precisa) `host.invokeCsFunc` → serviço .NET → motor.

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

#### New visual calculation `newVisualCalc`

- **Tipo de controle:** Button — dica: "Apply a calculation to a visual."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("newVisualCalc", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** visualCalcEagerService.enterVisualCalcModeSelectedVisual(...) - opens the visual calculation editor for the selected visual
- **Camada .NET:** none (visual calculations live in the visual query definition)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers) + DAX visual-calculation evaluation in AS
- **Entra:** selected visual
- **Muda no estado:** adds a visual calculation to the visual query
- **Sai:** visual calculation editor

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

## Grupo Date & time (`dateTimeSection`)

#### dt_dateTimeFlyout `dt_dateTimeFlyout`

- **Tipo de controle:** Control
- **Ponte / pseudocódigo:** Menu container (FlyoutAnchor/SplitButton): opens the items below; each item has its own handler
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** selection in the model
- **Muda no estado:** model change applied to the tabular model
- **Sai:** updated model

##### New date table `dt_newDateTable`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `dt_dateTimeFlyout`
- **Ponte / pseudocódigo:** dt_dateTimeFlyout (assisted date table feature switch) -> dateTableService
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** date range settings
- **Muda no estado:** calculated date table + date-table marking
- **Sai:** new Date table

##### Edit date table `dt_editDateTable`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `dt_dateTimeFlyout`
- **Ponte / pseudocódigo:** dt_dateTimeFlyout -> dateTableService
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** date table settings
- **Muda no estado:** date table expression updated
- **Sai:** updated Date table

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

## Grupo Page refresh (`pageRefreshSection`)

#### Change detection `changeDetection`

- **Tipo de controle:** ToggleButton — dica: "Automatically refresh reports connected to this model when a change in your data is detected."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindToggleButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindToggleButton("changeDetection", isEnabled, execute)`
- **Ponte / pseudocódigo:** Minerva dialog service; the result is committed as model changes via ModelAuthoringHostService
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** measure + interval
- **Muda no estado:** page refresh / change detection settings
- **Sai:** automatic page refresh

## Grupo Parameters (`parameterSection`)

#### New parameter `parameters`

- **Tipo de controle:** FlyoutMenu — dica: "Add parameters to visuals and DAX expressions to act as variables. Report readers can use slicers to adjust the inputs and see different outcomes."
- **Ponte / pseudocódigo:** Menu container (FlyoutAnchor/SplitButton): opens the items below; each item has its own handler
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** selection in the model
- **Muda no estado:** model change applied to the tabular model
- **Sai:** updated model

##### Numeric range `parameterNumericRange`

- **Tipo de controle:** Button — dica: "Adjust the numeric values used as inputs for visuals or DAX"
- **Handler na UI (JS):** `ModelingRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ModelingRibbonActor.bindButton("parameterNumericRange", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** Minerva dialog service; the result is committed as model changes via ModelAuthoringHostService
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** min, max, increment, default
- **Muda no estado:** calculated table GENERATESERIES + value measure (what-if parameter)
- **Sai:** parameter table and slicer

##### Fields `parameterFields`

- **Tipo de controle:** Button — dica: "Adjust the fields used to build visuals or referenced in DAX"
- **Handler na UI (JS):** `ModelingRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ModelingRibbonActor.bindButton("parameterFields", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** Minerva dialog service; the result is committed as model changes via ModelAuthoringHostService
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** list of fields
- **Muda no estado:** field-parameter calculated table
- **Sai:** parameter table and slicer

## Grupo Security (`securitySection`)

#### Manage roles `manageRoles`

- **Tipo de controle:** Button — dica: "Create, change, or delete security roles."
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindButton("manageRoles", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** dialogService.openRLSEditorDialog() (Minerva dialog in WebView2); edits are committed with modelAuthoringService.apply -> ModelAuthoringHostService
- **Camada .NET:** ModelAuthoringHostService.ModelAuthoringApply (on OK)
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** tables + DAX filter expressions
- **Muda no estado:** creates/edits roles and table permissions (RLS)
- **Sai:** Manage roles dialog

#### View as `viewAsRole`

- **Tipo de controle:** Button — dica: "See what's visible to people with different security roles and permissions."
- **Handler na UI (JS):** `ModelingRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `ModelingRibbonActorBase.bindButton("viewAsRole", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("Modeling.ShowEmulateRole").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "Modeling.ShowEmulateRole", json)
- **Camada .NET:** ModelingCommands.ShowEmulateRole - "View as" role emulation dialog over the local AS database
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** chosen roles / user
- **Muda no estado:** emulates the role for report queries (no model change)
- **Sai:** View as banner

## Grupo Q&A (`qnaGroup`)

#### Q&A setup `qnaTooling`

- **Tipo de controle:** Button — dica: "Teach Q&A to understand people better, review questions people have asked, and manage terms you've added."
- **Handler na UI (JS):** `QnaRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `QnaRibbonActor.bindButton("qnaTooling", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("LinguisticSchema.ShowQnaToolingDialog").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "LinguisticSchema.ShowQnaToolingDialog", json)
- **Camada .NET:** LinguisticSchemaCommands.ShowQnaToolingDialog (ReportViewClientHost) - Q&A setup dialog
- **Motor real:** Q&A linguistic schema on the tabular model (+ file system for import/export)
- **Entra:** questions/synonyms
- **Muda no estado:** linguistic schema updates
- **Sai:** Q&A setup dialog

#### Language `qnaLanguageFlyout`

- **Tipo de controle:** FlyoutMenu — dica: "Change the language used to ask questions in Q&A."
- **Handler na UI (JS):** `QnaRibbonActor`
- **Ponte / pseudocódigo:** QnaRibbonActor -> commandStore.LinguisticSchema.SetLinguisticSchemaLanguage
- **Camada .NET:** LinguisticSchemaCommands.SetLinguisticSchemaLanguage - sets the Q&A language on the model culture
- **Motor real:** Q&A linguistic schema on the tabular model
- **Entra:** language
- **Muda no estado:** Q&A language on the model
- **Sai:** menu

#### Linguistic schema `qnaLinguisticSchemaFlyout`

- **Tipo de controle:** FlyoutMenu — dica: "Import or export a file containing important information Q&A uses to understand your dataset and the custom terms you've taught Q&A to understand."
- **Handler na UI (JS):** `Menu`
- **Ponte / pseudocódigo:** Menu container: Import / Export / Learn more (QnaRibbonActor)
- **Camada .NET:** LinguisticSchemaCommands
- **Motor real:** Q&A linguistic schema on the tabular model (+ file system)
- **Entra:** choice
- **Muda no estado:** see items
- **Sai:** menu

##### Import `linguisticSchemaImport`

- **Tipo de controle:** Button — dica: "Import or export a file containing important information Q&A uses to understand your dataset and the custom terms you've taught Q&A to understand."
- **Handler na UI (JS):** `QnaRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `QnaRibbonActor.bindButton("linguisticSchemaImport", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("LinguisticSchema.ImportLinguisticSchema").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "LinguisticSchema.ImportLinguisticSchema", json)
- **Camada .NET:** LinguisticSchemaCommands.ImportLinguisticSchema (ReportViewClientHost) - opens a file picker and imports a Q&A linguistic schema (YAML) file
- **Motor real:** Q&A linguistic schema on the tabular model (+ file system for import/export)
- **Entra:** YAML linguistic schema file
- **Muda no estado:** replaces the model linguistic schema
- **Sai:** updated Q&A

##### Export `linguisticSchemaExport`

- **Tipo de controle:** Button — dica: "Import or export a file containing important information Q&A uses to understand your dataset and the custom terms you've taught Q&A to understand."
- **Handler na UI (JS):** `QnaRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `QnaRibbonActor.bindButton("linguisticSchemaExport", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("LinguisticSchema.ExportLinguisticSchema").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "LinguisticSchema.ExportLinguisticSchema", json)
- **Camada .NET:** LinguisticSchemaCommands.ExportLinguisticSchema - saves the model linguistic schema to a file
- **Motor real:** Q&A linguistic schema on the tabular model (+ file system for import/export)
- **Entra:** none
- **Muda no estado:** none
- **Sai:** YAML file on disk

##### Learn more `linguisticSchemaLearnMore`

- **Tipo de controle:** Button — dica: "Import or export a file containing important information Q&A uses to understand your dataset and the custom terms you've taught Q&A to understand."
- **Handler na UI (JS):** `QnaRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `QnaRibbonActor.bindButton("linguisticSchemaLearnMore", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("LinguisticSchema.ExplainLinguisticSchema").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "LinguisticSchema.ExplainLinguisticSchema", json)
- **Camada .NET:** LinguisticSchemaCommands.ExplainLinguisticSchema - opens documentation link
- **Motor real:** Q&A linguistic schema on the tabular model (+ file system for import/export)
- **Entra:** none
- **Muda no estado:** none
- **Sai:** web page opens

## Grupo Modeling (`modelingSection`)

#### Make changes to this model `enableModeling`

- **Tipo de controle:** Button — dica: "Make changes like renaming columns or adding data from other sources."
- **Handler na UI (JS):** `registerExecutionHandler`
- **Ponte / pseudocódigo:** registerExecutionHandler("enableModeling") -> commandStore.DataImport.ConvertLiveConnectToProxyModel.execute()
- **Camada .NET:** DataImportCommands.TryConvertToProxyModelIfNecessary -> liveConnectToLocalDatabaseConverter.TryConvertToProxyModelIfNecessary(report, database, ...) (turns a live connection into a local composite model)
- **Motor real:** Tabular model: ModelAuthoringHostService -> ModelAuthoringRoutingService -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine (TOM) -> local Analysis Services (msmdsrv.exe)
- **Entra:** live connection to a remote semantic model
- **Muda no estado:** adds a local model (DirectQuery to AS) so local tables/measures can be added
- **Sai:** composite model

