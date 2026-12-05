# Aba Home (`home`)

Origem: `desktop.min.js:185955 gT("home")`

Fluxo geral: botão na ribbon (WebView2) → RibbonActor registra o handler → serviço JS → (quando precisa) `host.invokeCsFunc` → serviço .NET → motor.

## Grupo Clipboard (`clipboardGroupSlr`)

#### Paste `paste`

- **Tipo de controle:** Button — dica: "Add a cut or copied selection to your document."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("paste", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** clipboard.canPaste() / clipboard.paste() (enable check / action)
- **Camada .NET:** DataClipboardHostService for cross-process clipboard (inferred)
- **Motor real:** Report clipboard / undo stack in the WebView2 report host
- **Entra:** clipboard content (visual or text)
- **Muda no estado:** pastes visual containers onto the current page (or text into the formula bar)
- **Sai:** pasted visual

#### Cut `cut`

- **Tipo de controle:** Button — dica: "Remove a selection so you can paste it somewhere else."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("cut", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** clipboard.cut() (enable check / action)
- **Camada .NET:** DataClipboardHostService for cross-process clipboard (inferred)
- **Motor real:** Report clipboard / undo stack in the WebView2 report host
- **Entra:** selected visuals
- **Muda no estado:** removes them from the page and puts them in the clipboard
- **Sai:** clipboard content

#### Copy `copy`

- **Tipo de controle:** Button — dica: "Copy a selection so you can paste it somewhere else."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindButton("copy", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** clipboard.copy() (enable check / action)
- **Camada .NET:** DataClipboardHostService for cross-process clipboard (inferred)
- **Motor real:** Report clipboard / undo stack in the WebView2 report host
- **Entra:** selected visuals
- **Muda no estado:** none (clipboard only)
- **Sai:** clipboard content

#### Format painter `formatPainter`

- **Tipo de controle:** ToggleButton — dica: "Like the formatting of something in your document? Use Format painter to apply that look to other content. 1. Select content with formatting you like. 2.  On the Home tab, choose Format painter. 3. Select something else to apply the formatting."
- **Handler na UI (JS):** `ExploreCanvasRibbonActor` via `bindToggleButton`
- **Registro (pseudocódigo):** `ExploreCanvasRibbonActor.bindToggleButton("formatPainter", isEnabled, execute)`
- **Ponte / pseudocódigo:** clipboard.canPasteFormat() / clipboard.canPasteFormat() / clipboard.copyFormat() / clipboard.clearFormatData() (enable check / action)
- **Camada .NET:** DataClipboardHostService for cross-process clipboard (inferred)
- **Motor real:** Report clipboard / undo stack in the WebView2 report host
- **Entra:** selected visual formatting
- **Muda no estado:** copies formatting into the format clipboard; next click applies it
- **Sai:** formatted target visual

## Grupo Data (`dataGroup`)

#### Get data `getDataSplitButton`

- **Tipo de controle:** SplitButton — dica: "Connect to data from multiple sources."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindSplitButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindSplitButton("getDataSplitButton", isEnabled, execute)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

##### Excel workbook `getDataExcel`

- **Tipo de controle:** Button — dica: "Import data from a Microsoft Excel workbook."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataExcel", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

##### Power BI ​​datasets `getDataPBIDatahubByDatasets`

- **Tipo de controle:** Button — dica: "Connect to a Semantic Model in Microsoft Fabric."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataPBIDatahubByDatasets", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

##### Dataflows `getDataDataflows`

- **Tipo de controle:** Button — dica: "Import data from a dataflow."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataDataflows", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

##### Dataverse `getDataDataverse`

- **Tipo de controle:** Button — dica: "Connect to Dataverse through its SQL endpoint."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataDataverse", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

##### SQL Server `getDataSQL`

- **Tipo de controle:** Button — dica: "Import data from a SQL Server database."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataSQL", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

##### Analysis Services `getDataAS`

- **Tipo de controle:** Button — dica: "Live connect or import data from a SQL Server Analysis Services database."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataAS", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

##### Text/CSV `getDataCsv`

- **Tipo de controle:** Button — dica: "Import data from a text or CSV file."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataCsv", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

##### Web `getDataWeb`

- **Tipo de controle:** Button — dica: "Import data from a web page."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataWeb", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

##### OData feed `getDataOData`

- **Tipo de controle:** Button — dica: "Import data from an OData feed."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataOData", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

##### Blank query `getDataBlankQuery`

- **Tipo de controle:** Button — dica: "Write a query from scratch."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataBlankQuery", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

##### Power BI Template Apps `getDataPBITemplateApps`

- **Tipo de controle:** Button — dica: "Install a prebuilt dataset and report in Power BI service."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataPBITemplateApps", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("Resource.TemplateApps").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "Resource.TemplateApps", json)
- **Camada .NET:** ResourceCommands.TemplateApps -> urlOpener.Open(go.microsoft.com/fwlink/?linkid=2134901)
- **Motor real:** Default browser via .NET IUrlOpener (no model or report change)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

##### More... `getDataMore`

- **Tipo de controle:** Button — dica: "Connect to data from multiple sources."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataMore", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

#### Excel workbook `getDataExcel`

- **Tipo de controle:** Button — dica: "Import data from a Microsoft Excel workbook."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataExcel", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

#### OneLake ​​catalog `getDataPBIDatahubSplitButton`

- **Tipo de controle:** SplitButton — dica: "OneLake catalog - discover data from your org."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataPBIDatahubSplitButton", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

##### Power BI ​​datasets `getDataPBIDatahubByDatasets`

- **Tipo de controle:** Button — dica: "Connect to a Semantic Model in Microsoft Fabric."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataPBIDatahubByDatasets", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

##### Datamarts (preview) `getDataPBIDatahubByDatamarts`

- **Tipo de controle:** Button — dica: "Connect to a Datamart in Microsoft Fabric."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataPBIDatahubByDatamarts", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

##### Lakehouses `getDataPBIDatahubByLakehouses`

- **Tipo de controle:** Button — dica: "Connect to a Lakehouse in Microsoft Fabric."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataPBIDatahubByLakehouses", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

##### Warehouses `getDataPBIDatahubByDatawarehouses`

- **Tipo de controle:** Button — dica: "Connect to a Warehouse in Microsoft Fabric."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataPBIDatahubByDatawarehouses", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

##### KQL Databases `getDataPBIDatahubByKustoDatabases`

- **Tipo de controle:** Button — dica: "Connect to a KQL Database in Microsoft Fabric."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataPBIDatahubByKustoDatabases", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

##### SQL databases `getDataPBIDatahubBySQLDbNativeArtifacts`

- **Tipo de controle:** Button — dica: "Connect to a SQL Database in Microsoft Fabric."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataPBIDatahubBySQLDbNativeArtifacts", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

##### Warehouse snapshots `getDataPBIDatahubByWarehouseSnapshots`

- **Tipo de controle:** Button — dica: "Connect to a Warehouse Snapshot in Microsoft Fabric."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataPBIDatahubByWarehouseSnapshots", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

#### SQL Server `getDataSQL`

- **Tipo de controle:** Button — dica: "Import data from a SQL Server database."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataSQL", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

#### Enter data `enterData`

- **Tipo de controle:** Button — dica: "Create a new table by typing or pasting in new content."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("enterData", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** typed rows in the Create table dialog (InlineTableFormula)
- **Muda no estado:** adds an M query with a compressed inline table (Table.FromRows/Binary) and loads it to the model
- **Sai:** new import table

#### Dataverse `getDataDataverse`

- **Tipo de controle:** Button — dica: "Connect to Dataverse through its SQL endpoint."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataDataverse", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.Connect").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.Connect", json)
- **Camada .NET:** DataImportCommands.Connect -> ShowPQOAnnouncementDialog, EnsureLoaded, TryConvertToProxyModelIfNecessary, CreateDataImporter(...) -> mashupEditorService.GetData(windowService, importer, SourceId, TargetQueryGroupId, DataSourceTemplateProvider)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

#### Recent sources `getDataRecent`

- **Tipo de controle:** FlyoutMenu — dica: "Manage and connect to recent sources."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindMenu`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindMenu("getDataRecent", isEnabled, execute)`
- **Ponte / pseudocódigo:** Menu container (FlyoutAnchor/SplitButton): opens the items below; each item has its own handler
- **Camada .NET:** DataImportCommands.ShowManageRecentDataSourcesDialog -> ManageRecentSourcesDialogBase.Show(owner, uiHost, FormulaHistoryEntryService) -> ConnectFromRecent(selected)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** FormulaHistoryEntry list (up to 15 entries, maxHistoryEntries)
- **Muda no estado:** reconnects to a recent source and adds queries
- **Sai:** menu of recent sources

##### More... `getDataRecentMore`

- **Tipo de controle:** Button — dica: "Manage and connect to recent sources."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("getDataRecentMore", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.ShowManageRecentDataSourcesDialog").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.ShowManageRecentDataSourcesDialog", json)
- **Camada .NET:** DataImportCommands.ShowManageRecentDataSourcesDialog -> ManageRecentSourcesDialogBase.Show(owner, uiHost, FormulaHistoryEntryService) -> ConnectFromRecent(selected)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** source kind (bi.* enum: Excel, SQL, Web, OData, Csv, Dataverse, OneLake...)
- **Muda no estado:** adds Power Query queries (M formulas) to the Mashup package; on Load, tables are created in the local AS model
- **Sai:** Get data / Navigator dialog; new tables in the Data pane

## Grupo Queries (`queriesGroup`)

#### Transform data `editQueriesSplit`

- **Tipo de controle:** SplitButton — dica: "Use the Power Query editor to connect, prepare, and transform data. "
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindSplitButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindSplitButton("editQueriesSplit", isEnabled, execute)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.EditQueries").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.EditQueries", json)
- **Camada .NET:** DataImportCommands.EditQueries -> TryConvertToProxyModelIfNecessary, EnsureLoaded -> CreateDataImporter(...).EditQueries(activeQuery, commitPoint) (opens the Power Query editor window)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** current queries + active query
- **Muda no estado:** opens the Power Query editor; edits change the M package (pending until Apply)
- **Sai:** Power Query editor window

##### Transform data `editQueries`

- **Tipo de controle:** Button — dica: "Use the Power Query editor to connect, prepare, and transform data. "
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("editQueries", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.EditQueries").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.EditQueries", json)
- **Camada .NET:** DataImportCommands.EditQueries -> TryConvertToProxyModelIfNecessary, EnsureLoaded -> CreateDataImporter(...).EditQueries(activeQuery, commitPoint) (opens the Power Query editor window)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** dialog input
- **Muda no estado:** Power Query package (M queries / parameters)
- **Sai:** dialog

##### Edit parameters `editQueryParameters`

- **Tipo de controle:** Button — dica: "Use the Power Query editor to connect, prepare, and transform data. "
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("editQueryParameters", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.EditParameters").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.EditParameters", json)
- **Camada .NET:** DataImportCommands.EditParameters (DataImportParameters) - Power Query parameters dialog
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** dialog input
- **Muda no estado:** Power Query package (M queries / parameters)
- **Sai:** dialog

##### Edit variables `editQueryVariables`

- **Tipo de controle:** Button — dica: "Use the Power Query editor to connect, prepare, and transform data. "
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("editQueryVariables", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.EditVariables").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.EditVariables", json)
- **Camada .NET:** DataImportCommands.EditVariables (DataImportParameters) - Power Query variables dialog
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** dialog input
- **Muda no estado:** Power Query package (M queries / parameters)
- **Sai:** dialog

##### Data source settings `editDataSourceSettings`

- **Tipo de controle:** Button — dica: "Manage settings for your data sources."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("editDataSourceSettings", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.ShowDataSourceSettingsDialog").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.ShowDataSourceSettingsDialog", json)
- **Camada .NET:** DataImportCommands.ShowDataSourceSettingsDialog -> database.GetDataSourceUI().Show(report, windowService) -> Report.SetDatabase(result)
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** dialog input
- **Muda no estado:** Power Query package (M queries / parameters)
- **Sai:** dialog

#### Refresh `refreshQueries`

- **Tipo de controle:** Button — dica: "Refresh all tables to access the latest schema and data."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("refreshQueries", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("DataImport.RefreshAllQueries").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "DataImport.RefreshAllQueries", json)
- **Camada .NET:** DataImportCommands.RefreshAllQueries -> reportManager.GetDatabase(); live connection: database.RefreshData(); else Report.Queries.GetQueriesToRefreshWhenRefreshingAll -> KoLoadToReportDialog.TryShowDialogForQueries(..., QueryLoadStages.SynchronizeSchemaAndEvaluate(RefreshMode.ForceRefresh))
- **Motor real:** Power Query / Mashup engine (Microsoft.Mashup.*, Microsoft.MashupEngine.dll, Power Query editor)
- **Entra:** all loadable queries
- **Muda no estado:** Mashup re-evaluates every query and AS re-processes the tables (QueryLoadStages.SynchronizeSchemaAndEvaluate ForceRefresh)
- **Sai:** Load progress dialog; updated data and schema

#### Refresh `refreshQueriesSplit`

- **Tipo de controle:** SplitButton — dica: "Refresh all tables to access the latest schema and data."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindSplitButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindSplitButton("refreshQueriesSplit", isEnabled, execute)`
- **Ponte / pseudocódigo:** desktopModelingService.refreshAllQueries_SchemaAndData() -> host.invokeCsFunc("ModelAuthoringHostService", "RefreshAllQueries_SchemaAndData")
- **Camada .NET:** ModelAuthoringHostService.RefreshAllQueries_SchemaAndData
- **Motor real:** Power Query evaluation + Analysis Services processing (msmdsrv.exe)
- **Entra:** all queries
- **Muda no estado:** see items
- **Sai:** menu

##### Refresh schema and data `refreshSchemaAndData`

- **Tipo de controle:** Button — dica: "Refresh all tables to access the latest schema and data."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("refreshSchemaAndData", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** desktopModelingService.refreshAllQueries_SchemaAndData() -> host.invokeCsFunc("ModelAuthoringHostService", "RefreshAllQueries_SchemaAndData")
- **Camada .NET:** ModelAuthoringHostService.RefreshAllQueries_SchemaAndData
- **Motor real:** Power Query evaluation + Analysis Services processing (msmdsrv.exe)
- **Entra:** all queries
- **Muda no estado:** Mashup re-evaluates schema and data; AS re-processes
- **Sai:** refreshed tables

##### Refresh schema `refreshSchema`

- **Tipo de controle:** Button — dica: "Refresh all tables to access the latest schema and data."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("refreshSchema", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** desktopModelingService.refreshAllQueries_SchemaOnly() -> host.invokeCsFunc("ModelAuthoringHostService", "RefreshAllQueries_SchemaOnly")
- **Camada .NET:** ModelAuthoringHostService.RefreshAllQueries_SchemaOnly
- **Motor real:** Power Query evaluation + Analysis Services processing (msmdsrv.exe)
- **Entra:** all queries
- **Muda no estado:** schema-only refresh (columns/types) without loading data
- **Sai:** updated schema

##### Refresh data `refreshData`

- **Tipo de controle:** Button — dica: "Refresh all tables to access the latest schema and data."
- **Handler na UI (JS):** `DataImportRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `DataImportRibbonActor.bindButton("refreshData", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** desktopModelingService.refreshAllQueries_DataOnly() -> host.invokeCsFunc("ModelAuthoringHostService", "RefreshAllQueries_DataOnly")
- **Camada .NET:** ModelAuthoringHostService.RefreshAllQueries_DataOnly
- **Motor real:** Power Query evaluation + Analysis Services processing (msmdsrv.exe)
- **Entra:** all queries
- **Muda no estado:** data-only refresh, schema kept
- **Sai:** refreshed data

## Grupo Insert (`insertGroup`)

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

## Grupo Calculations (`homeCalculationsGroup`)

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

## Grupo Sensitivity (`informationProtectionGroup`)

#### Sensitivity `sensitivityLabel`

- **Tipo de controle:** Control
- **Handler na UI (JS):** `InformationProtectionRibbonActor`
- **Ponte / pseudocódigo:** InformationProtectionRibbonActor -> InformationProtectionHostService
- **Camada .NET:** InformationProtectionHostService (Microsoft.Mashup.InformationProtection)
- **Motor real:** Microsoft Information Protection label on the .pbix file
- **Entra:** label chosen by the user
- **Muda no estado:** sensitivity label stored on the file
- **Sai:** label shown in title bar

## Grupo Share (`shareGroup`)

#### Publish `publish`

- **Tipo de controle:** Button — dica: "Publish this report online in the Power BI service."
- **Handler na UI (JS):** `ShareRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ShareRibbonActor.bindButton("publish", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("File.Publish").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "File.Publish", json)
- **Camada .NET:** CommandStoreHostService.InteropCommandFactory.CreateAndAddPublish -> FileApplicationCommands.Publish(PublishCommandParameter(report, queryErrorEditor, ReportViewClientHost, EditorRibbonButtonPowerBIPublish))
- **Motor real:** Power BI service (cloud) through .NET host services
- **Entra:** current .pbix report + model
- **Muda no estado:** saves if needed, uploads to a workspace
- **Sai:** Publish dialog and link in the service

## Grupo Copilot (`copilotGroup`)

#### Copilot setup `verifiedAnswersDialog`

- **Tipo de controle:** Button — dica: "Improve how Copilot responds to questions about your data."
- **Handler na UI (JS):** `ReportAuthoringCopilotRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ReportAuthoringCopilotRibbonActor.bindButton("verifiedAnswersDialog", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** ReportAuthoringCopilotRibbonActor -> Copilot pane / dialogs
- **Camada .NET:** CopilotOrchestratorHostService, VerifiedAnswersHostService
- **Motor real:** Copilot (Fabric/Power BI cloud service)
- **Entra:** visual + phrases
- **Muda no estado:** verified answers stored for Copilot
- **Sai:** Verified answers dialog

#### Prep data for AI `copilotToolingDialog`

- **Tipo de controle:** Button — dica: "Improve Copilot insights by prepping your semantic model for AI."
- **Handler na UI (JS):** `ReportAuthoringCopilotRibbonActor` via `bindButton`
- **Registro (pseudocódigo):** `ReportAuthoringCopilotRibbonActor.bindButton("copilotToolingDialog", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** ReportAuthoringCopilotRibbonActor -> Copilot pane / dialogs
- **Camada .NET:** CopilotOrchestratorHostService, VerifiedAnswersHostService
- **Motor real:** Copilot (Fabric/Power BI cloud service)
- **Entra:** instructions
- **Muda no estado:** Copilot settings for the model
- **Sai:** Copilot tooling dialog

#### Copilot `copilotPane`

- **Tipo de controle:** ToggleButton — dica: "Uncover insights in your data with the help of AI."
- **Handler na UI (JS):** `ReportAuthoringCopilotRibbonActor` via `bindToggleButton`
- **Registro (pseudocódigo):** `ReportAuthoringCopilotRibbonActor.bindToggleButton("copilotPane", isEnabled, execute)`
- **Ponte / pseudocódigo:** ExploreCanvasRibbonActor -> report view settings / layout service
- **Camada .NET:** ReportViewSettingsHostService (inferred)
- **Motor real:** Report/visual layer (Minerva/Explore canvas in WebView2: in-memory report definition - pages, visual containers)
- **Entra:** user prompt
- **Muda no estado:** may create visuals/pages through Copilot
- **Sai:** Copilot pane

