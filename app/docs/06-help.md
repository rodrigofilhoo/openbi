# Aba Help (`help`)

Origem: `desktop.min.js:184593 gT("help")`

Fluxo geral: botão na ribbon (WebView2) → RibbonActor registra o handler → serviço JS → (quando precisa) `host.invokeCsFunc` → serviço .NET → motor.

## Grupo Info (`infoGroup`)

#### About `about`

- **Tipo de controle:** Button — dica: "See what version of Power BI you're using and get session information (which is useful if you're submitting a support ticket)."
- **Handler na UI (JS):** `HelpRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `HelpRibbonActorBase.bindButton("about", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("Help.About").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "Help.About", json)
- **Camada .NET:** HelpCommands.About -> windowService.ShowDialog(about dialog)
- **Motor real:** Default browser via .NET IUrlOpener (no model or report change)
- **Entra:** none
- **Muda no estado:** none
- **Sai:** web page opens in the browser

## Grupo Help (`helpGroup`)

#### Guided learning `guidedLearning`

- **Tipo de controle:** Button — dica: "Learn how to accomplish tasks and use different features in Power BI."
- **Handler na UI (JS):** `HelpRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `HelpRibbonActorBase.bindButton("guidedLearning", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("Help.GuidedLearning").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "Help.GuidedLearning", json)
- **Camada .NET:** HelpCommands.GuidedLearning -> urlOpener.Open(go.microsoft.com/fwlink/?linkid=855940)
- **Motor real:** Default browser via .NET IUrlOpener (no model or report change)
- **Entra:** none
- **Muda no estado:** none
- **Sai:** web page opens in the browser

#### Training videos `trainingVideos`

- **Tipo de controle:** Button — dica: "Learn from Power BI experts on YouTube."
- **Handler na UI (JS):** `HelpRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `HelpRibbonActorBase.bindButton("trainingVideos", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("Help.TrainingVideos").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "Help.TrainingVideos", json)
- **Camada .NET:** HelpCommands.TrainingVideos -> urlOpener.Open(go.microsoft.com fwlink)
- **Motor real:** Default browser via .NET IUrlOpener (no model or report change)
- **Entra:** none
- **Muda no estado:** none
- **Sai:** web page opens in the browser

#### Documentation `documentation`

- **Tipo de controle:** Button — dica: "Learn how to accomplish tasks and use different features in Power BI"
- **Handler na UI (JS):** `HelpRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `HelpRibbonActorBase.bindButton("documentation", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("Help.Documentation").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "Help.Documentation", json)
- **Camada .NET:** HelpCommands.Documentation -> urlOpener.Open(go.microsoft.com/fwlink/?linkid=2146105 + query)
- **Motor real:** Default browser via .NET IUrlOpener (no model or report change)
- **Entra:** none
- **Muda no estado:** none
- **Sai:** web page opens in the browser

#### Support `support`

- **Tipo de controle:** Button — dica: "Search for help with specific issues or report a problem."
- **Handler na UI (JS):** `HelpRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `HelpRibbonActorBase.bindButton("support", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("Help.Support").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "Help.Support", json)
- **Camada .NET:** HelpCommands.Support -> urlOpener.Open(go.microsoft.com fwlink)
- **Motor real:** Default browser via .NET IUrlOpener (no model or report change)
- **Entra:** none
- **Muda no estado:** none
- **Sai:** web page opens in the browser

## Grupo Community (`community`)

#### Power BI blog `powerBIBlog`

- **Tipo de controle:** Button — dica: "Learn about new features and read updates from our team."
- **Handler na UI (JS):** `HelpRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `HelpRibbonActorBase.bindButton("powerBIBlog", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("Community.PowerBIBlog").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "Community.PowerBIBlog", json)
- **Camada .NET:** CommunityCommands.PowerBIBlog -> urlOpener.Open(fwlink)
- **Motor real:** Default browser via .NET IUrlOpener (no model or report change)
- **Entra:** none
- **Muda no estado:** none
- **Sai:** web page opens in the browser

#### Community `community`

- **Tipo de controle:** Button — dica: "Connect, learn, and share with experts and peers in the Power BI Community."
- **Handler na UI (JS):** `HelpRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `HelpRibbonActorBase.bindButton("community", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("Community.Community").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "Community.Community", json)
- **Camada .NET:** CommunityCommands.Community -> urlOpener.Open(fwlink)
- **Motor real:** Default browser via .NET IUrlOpener (no model or report change)
- **Entra:** none
- **Muda no estado:** none
- **Sai:** web page opens in the browser

#### Power BI for developers `powerBIForDevelopers`

- **Tipo de controle:** Button — dica: "Get Power BI report samples in multiple formats."
- **Handler na UI (JS):** `HelpRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `HelpRibbonActorBase.bindButton("powerBIForDevelopers", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("Community.PowerBIForDevelopers").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "Community.PowerBIForDevelopers", json)
- **Camada .NET:** CommunityCommands.PowerBIForDevelopers -> urlOpener.Open(fwlink)
- **Motor real:** Default browser via .NET IUrlOpener (no model or report change)
- **Entra:** none
- **Muda no estado:** none
- **Sai:** web page opens in the browser

#### Submit an idea `submitAnIdea`

- **Tipo de controle:** Button — dica: "Submit ideas for new features or make suggestions to improve existing ones."
- **Handler na UI (JS):** `HelpRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `HelpRibbonActorBase.bindButton("submitAnIdea", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("Community.SubmitAnIdea").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "Community.SubmitAnIdea", json)
- **Camada .NET:** CommunityCommands.SubmitAnIdea -> urlOpener.Open(fwlink)
- **Motor real:** Default browser via .NET IUrlOpener (no model or report change)
- **Entra:** none
- **Muda no estado:** none
- **Sai:** web page opens in the browser

#### External tools `downloadTools`

- **Tipo de controle:** Button — dica: "Browse and download community tools that integrate with Power BI."
- **Handler na UI (JS):** `HelpRibbonActorBase` via `bindButtonTo`
- **Registro (pseudocódigo):** `HelpRibbonActorBase.bindButtonTo("downloadTools", isEnabled, execute)`
- **Ponte / pseudocódigo:** DesktopCommand("Community.DownloadTools").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "Community.DownloadTools", json)
- **Camada .NET:** CommunityCommands.DownloadTools -> IExternalToolsManager / urlOpener (fwlink 2112737)
- **Motor real:** Default browser via .NET IUrlOpener (no model or report change)
- **Entra:** none
- **Muda no estado:** none
- **Sai:** web page opens in the browser

## Grupo Resources (`resources`)

#### Sample reports `samples`

- **Tipo de controle:** Button — dica: "Get Power BI report samples in multiple formats."
- **Handler na UI (JS):** `HelpRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `HelpRibbonActorBase.bindButton("samples", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("Community.Samples").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "Community.Samples", json)
- **Camada .NET:** CommunityCommands.Samples -> urlOpener.Open(fwlink)
- **Motor real:** Default browser via .NET IUrlOpener (no model or report change)
- **Entra:** none
- **Muda no estado:** none
- **Sai:** web page opens in the browser

#### Community galleries `communityGalleries`

- **Tipo de controle:** Button — dica: "View example reports created by experts in the Power BI community."
- **Handler na UI (JS):** `HelpRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `HelpRibbonActorBase.bindButton("communityGalleries", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("Community.Gallery").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "Community.Gallery", json)
- **Camada .NET:** CommunityCommands.Gallery -> urlOpener.Open(fwlink)
- **Motor real:** Default browser via .NET IUrlOpener (no model or report change)
- **Entra:** none
- **Muda no estado:** none
- **Sai:** web page opens in the browser

#### Partner showcase `partnerShowcase`

- **Tipo de controle:** Button — dica: "Browse reports and business intelligence solutions created by our experienced consulting partners."
- **Handler na UI (JS):** `HelpRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `HelpRibbonActorBase.bindButton("partnerShowcase", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("Resource.PartnerShowcase").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "Resource.PartnerShowcase", json)
- **Camada .NET:** ResourceCommands.PartnerShowcase -> urlOpener.Open(go.microsoft.com/fwlink/?linkid=838918) + telemetry
- **Motor real:** Default browser via .NET IUrlOpener (no model or report change)
- **Entra:** none
- **Muda no estado:** none
- **Sai:** web page opens in the browser

#### Consulting services `consultingServices`

- **Tipo de controle:** Button — dica: "Browse workshops and other services offered by third-party consultants."
- **Handler na UI (JS):** `HelpRibbonActorBase` via `bindButton`
- **Registro (pseudocódigo):** `HelpRibbonActorBase.bindButton("consultingServices", isEnabled, execute, tooltip?)`
- **Ponte / pseudocódigo:** DesktopCommand("Resource.Consulting").execute(args) -> host.invokeCsFunc("CommandStoreHostService", "Execute", "Resource.Consulting", json)
- **Camada .NET:** ResourceCommands.Consulting -> urlOpener.Open(go.microsoft.com/fwlink/?linkid=864521)
- **Motor real:** Default browser via .NET IUrlOpener (no model or report change)
- **Entra:** none
- **Muda no estado:** none
- **Sai:** web page opens in the browser

