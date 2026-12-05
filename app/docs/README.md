# Mapa da ribbon do Power BI Desktop

Gerado a partir do bundle `desktop.min.js` (WebView2) e da DLL `Microsoft.PowerBI.Client.Windows.dll`. Nada foi executado.

## Arquitetura

- Ribbon UI = Angular/Office-style web ribbon inside WebView2 (report view bundle desktop.min.js).
- Tabs: AddRibbonTab(tabId, groupIds, {title, keytip, tabType}). Contextual tabs set tabType "contextual" and are shown by ModelingRibbonActorBase.bindTab (selection contains Table/Column/Measure) or by visual selection.
- Groups: AddControlGroup(groupId, {title, controlIds, layouts, scaling}). Controls: ButtonModel, ToggleButtonModel, SplitButtonModel, FlyoutAnchorModel, ComboBox, Gallery.
- Behaviour: each *RibbonActor calls bindButton/bindToggleButton/bindSplitButton/bindComboBox(id, isEnabled, execute, tooltip) -> ribbonManager.registerExecutionHandler + registerStateHandler.
- Bridge to .NET: DesktopCommand.execute -> host.invokeCsFunc("CommandStoreHostService","Execute", commandName, json); .NET CommandStoreHostService.Execute looks the name up in a dictionary filled by InitializeCommands and runs the ICompositeCommand.
- Model edits: modelAuthoringService.apply({changes}) -> ModelAuthoringHostService.ModelAuthoringApply -> ModelAuthoringRoutingService.RouteAsync -> RouteToLocalModel -> DesktopModelingHost -> Microsoft.PowerBI.Modeling.Engine -> msmdsrv.exe.
- Report edits (insert visual, pages, arrange, themes): eventBridge.publishToChannel(...) handled inside the report canvas; persisted when the file is saved.

## Abas

- [Home](01-home.md) — 8 grupos, 25 comandos
- [Insert](02-insert.md) — 6 grupos, 15 comandos
- [Modeling](03-modeling.md) — 9 grupos, 17 comandos
- [View](04-view.md) — 5 grupos, 20 comandos
- [Optimize](05-optimize.md) — 4 grupos, 7 comandos
- [Help](06-help.md) — 4 grupos, 14 comandos
- [Table tools](07-table-tools.md) — 4 grupos, 8 comandos
- [Column tools](08-column-tools.md) — 7 grupos, 14 comandos
- [Measure tools](09-measure-tools.md) — 4 grupos, 10 comandos
- [Format](10-format.md) — 2 grupos, 18 comandos
- [Data / Drill](11-data-drill.md) — 5 grupos, 12 comandos
