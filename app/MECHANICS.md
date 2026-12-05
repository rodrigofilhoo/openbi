# Mecânica da ribbon do Power BI Desktop (mapa extraído)

Este app mostra cada botão da ribbon, quem trata o clique e qual motor faz o trabalho de verdade. Ele executa cada comando num modelo e num relatório simulados. Detalhes por aba ficam em `docs/` e os dados em `data/ribbon.json`.

## Arquitetura
1. **Ribbon (WebView2):** uma ribbon web dentro de `WebView2Resources/minerva/scripts/desktop.min.js`.
   - Abas: AddRibbonTab. Grupos: AddControlGroup.
   - Controles: Button, ToggleButton, FlyoutAnchor, SplitButton, ComboBox.
2. **Handlers JS:** classes `*RibbonActor` registram handlers com `bindButton`, `bindToggleButton`, `bindSplitButton` e similares (registerExecutionHandler / registerStateHandler).
3. **Pontes para o .NET:**
   - Comandos do app: `DesktopCommand.execute` → `invokeCsFunc("CommandStoreHostService","Execute")`.
   - Edições do modelo: `modelAuthoringService.apply`, com debounce de 300 ms → `ModelAuthoringHostService.ModelAuthoringApply`.
   - Mudanças no relatório: ficam no canvas, via eventBridge.
4. **.NET** (`Microsoft.PowerBI.Client.Windows.dll`): `CommandStoreHostService`, `DataImportCommands`, `ModelAuthoringRoutingService` → `RouteToLocalModel`.
5. **Motores:**
   - Power Query / Mashup: obter dados, transformar, atualizar.
   - Modelo tabular: TOM → msmdsrv local, para medidas, colunas, tabelas, relações e RLS.
   - Camada de relatório e visuais.
   - Consultas DAX dos visuais.
   - Só interface (painéis).
   - Navegador, nos links de Ajuda.
   - Serviços na nuvem.

## Regras e constantes
| Regra | Valor | Fonte |
|---|---|---|
| Debounce de edição do modelo | 300 ms | desktop.min.js modelChangeDebounceTime |
| Fontes recentes guardadas | 15 | maxHistoryEntries |
| Título de fonte recente | 100 caracteres | truncamento no desktop.min.js |
| Dica (tooltip) de fonte recente | 512 caracteres | truncamento no desktop.min.js |
| Tamanho máximo de nome | 512 | validação de nomes |
| Nomes duplicados | "base", "base 2", "base 3"… | makeName |
| Nome reservado de tabela | "Measures" | validação de tabela |
| Nova medida | expressão vazia, tipo WholeNumber, na tabela selecionada | newMeasureCreated |
| Unicidade de medida | entre todas as medidas + colunas da tabela-mãe | validação de nomes |
| Abas contextuais | Table tools, Column tools e Measure tools aparecem com a seleção no modelo; Format e Data/Drill aparecem com um visual selecionado | state handlers |

## Código lido (descompilação)
O programa principal `PBIDesktop.exe` é .NET puro (IL-only, 170 tipos, 1423 métodos). Ele não tem funções nativas, então `native_function_pseudocode` não tem o que ler. Por isso as regras foram lidas no IL descompilado (ILSpy) das DLLs que ele carrega e no script da ribbon. Os endereços abaixo são RVAs de IL (onde começa o corpo de cada método) e linhas do `desktop.min.js` formatado.

| Função | Endereço | O que faz (e o que o app usa) |
|---|---|---|
| `NameValidator.makeName` | desktop.min.js:333365 | Tenta "Base". Se for duplicado, conta a partir de 2: "Base 2", "Base 3"… Separador " " (ou "_" em funções). Nome restrito: o contador sai de 0 e vai a 2. Nome longo demais: corta 1 caractere (no máximo 512) e recomeça sem número. → `Sim::make_name_with` |
| `NameValidator.validateNameText` | desktop.min.js:333395 | Vazio após trim → erro. Mais de 512 → longo demais. Tabela com nome **exatamente** "Measures" → restrito. → `validate_name_text` |
| `areNamesEquivalentInModel` | desktop.min.js:333451 | `localeCompare(..., {sensitivity:"base"})`: ignora maiúsculas **e acentos**. → `names_equivalent` |
| `validateTableNameUniqueness` | desktop.min.js:333411 | Único entre tabelas e expressões M. → `make_table_name` |
| `validateColumnNameUniqueness` | desktop.min.js:333415 | Único entre hierarquias, colunas e medidas da mesma tabela. → `column_taken` |
| `validateMeasureNameUniqueness` | desktop.min.js:333435 | Colunas da tabela-mãe e depois todas as medidas do modelo. → `measure_taken` |
| `applyModelChanges` | desktop.min.js:182507 | Enfileira as mudanças e reinicia o timer de 300 ms a cada mudança. Quando o timer dispara, envia um único `apply({changes})` com os renames no fim. → `Sim::tick`, `order_model_changes` |
| `RecentSources.update` / `truncate` | desktop.min.js:179922 / 179954 | 15 entradas. Título cortado em 100 e dica em 512, sempre com "..." no fim. → `truncate_recent` |
| `CommandStoreHostService.Execute` | IL RVA 0x24928 (`InitializeCommands` 0x24420) | Recebe o nome do comando vindo do JS e chama o `applicationCommands` correspondente. |
| `DataImportCommands.Connect` | IL RVA 0xa531c | "Obter dados" → editor do Mashup. |
| `DataImportCommands.ConnectFromRecent` | IL RVA 0xa53b8 | Fontes recentes. |
| `DataImportCommands.RefreshAllQueries` | IL RVA 0xa502c | Atualizar → `DesktopModelingHost.TryPrepareLoadToModel` (0x81f40) → `LoadToModel` (0x81ff0) → `IModelingEngine.LoadModel` e depois detecção de relações. |
| `DesktopModelingHost.RouteToLocalModel` | IL RVA 0x824e0 | Lê a versão do modelo e escolhe o escopo da mudança (fora de banda se houver rollback). Depois chama `IModelingEngine.RouteModelChangeAsync` sobre a sessão, cujo `TomDatabase.Server` é um `ITomServer` (TOM) ligado ao msmdsrv local. |
| `ModelAuthoringRoutingService.RouteToLocalModel` | IL RVA 0x7e304 | Ponte entre `ModelAuthoringApply` e o host acima. |

## Lote 1: visuais, buckets e formatação (ver docs/lote1)
| Regra | Onde no código | Como o app usa |
|---|---|---|
| O catálogo tem 59 tipos de visual; cada um tem uma fábrica de capabilities | desktop.min.js, módulo 901512, objeto `K` (l. 102596) | lista "Visuais nativos" |
| Um bucket `Grouping` só aceita colunas. Um bucket `Measure` aceita medidas ou colunas numéricas agregadas ("Soma de"). `requiredTypes` exige numérico | dataRoles de cada fábrica (ex.: 452137, função `p`) | `visuals::accepts` |
| Vale o primeiro conjunto de `conditions` satisfeito. Em colunas e barras: Legenda ≤ 1 campo; com Legenda, Valores ≤ 1; Gradiente só sem Legenda | módulo 452137, `dataViewMappings[].conditions` | `active_mapping`, `role_max` |
| Cartões de formatação = `objects`; o tipo de cada propriedade decide o controle | `objects` das fábricas + descritores do módulo 554104 | painel "Formatar visual" |
| Escala de cores: o padrão vem de minimum/center/maximum do tema; regras só para cor e ícone | desktop.conditional-formatting-dialog.min.js | docs/lote1/04 |
| Cores das séries: `dataColors` do tema, em ordem | BaseThemes/CY26SU08.json e BuiltInThemes/* | seletor de tema + gráfico |

### Lote 1 no .NET (Microsoft.PowerBI.Client.Windows.dll, IL descompilado)
Uma nova verificação confirmou que `PBIDesktop.exe` não tem funções nativas nem strings nativas (evidências `ev_a3974bc5…` e `ev_db9a663a…`), então `native_function_pseudocode` não se aplica. Os corpos IL abaixo foram lidos e os RVAs conferidos com `managed_members_list` (`ev_31a589d5…`). Em `BrowseForTheme`, só exceções "seguras" (`SafeExceptions.IsSafeException`) viram a mensagem de falha; as demais seguem adiante.
| Função | Endereço | Regra real | Como o app usa |
|---|---|---|---|
| `ExplorationThemeRibbonActorHostService.BrowseForTheme` | IL RVA 0x27bf8 | Abre o diálogo com o filtro "*.json" e a opção "*.*". Lê o arquivo inteiro como texto e devolve esse texto ao relatório. Se falhar, mostra `ImportCustomReportThemeFailureMessage(nome do arquivo)` e devolve null | botão "Procurar tema": `import_theme_file`, aceita qualquer extensão e lê `name` e `dataColors` |
| `ExplorationThemeRibbonActorHostService.OpenOnlineThemeGallery` | IL RVA 0x27bdb | Abre `ReportThemeGalleryUrl` (fwlink 2004219) | só documentado |
| `ExplorationThemeRibbonActorHostService.LearnMore` | IL RVA 0x27cb0 | Abre `ReportThemeHelpUrl` (fwlink 839379) | só documentado |
| `PowerBIConstants.BuiltInReportThemeNames` | constantes (Client.Shared.dll) | 20 nomes, de Bloom a Twilight; Executive aponta para "NewExecutive" | ordem do menu de temas; arquivos fora da lista (Accessible*, CopilotDefault) vêm depois, marcados |
| `AppThemeHostService.SetAppTheme` / `GetClientAppThemeName` | IL RVA 0x23434 / 0x234b8 | Tema da interface: "dark"→Dark; "powerbi-teal"→Teal; "light", "fluent-teal" e "fluent-no-header-teal"→Light. Um nome desconhecido cai em "powerbi-teal" | só documentado (é o tema do app, não do relatório) |
| `CustomVisualsHostService.ImportCustomVisualFromFile` | IL RVA 0x25464 | Mostra primeiro o aviso de segurança, se a opção estiver ligada. Filtro "*.pbiviz" (opção "*.*"). Lê o pacote com `CustomVisualPackageReader.ReadPackage`, marca `IsPrivateVisual = true` e chama `AddCustomVisual` | só documentado (o lote 1 cobre os visuais nativos) |
| `AreCustomVisualsEnabledGroupPolicy` | registro | As chaves "EnableCustomVisuals" e "EnableUncertifiedVisuals" bloqueiam visuais personalizados ou não certificados | só documentado |

## Novo visual → edição → salvar (ver docs/fluxo-novo-visual.md)
Conferido de novo: `PBIDesktop.exe` é .NET, sem strings nem funções nativas (`native_strings_find "Visual"` = 0, evidência `ev_e06937d5…`). O fluxo inteiro roda no script do relatório; os endereços abaixo são linhas do `desktop.min.js` formatado.

| Função (desktop.min.js formatado) | Linha | Regra real | No app |
|---|---|---|---|
| `ExploreCanvasRibbonActor` `insertVisual` | 183371 | Publica `bYR { visualType: undefined }` | botão "Novo visual" e o botão da ribbon |
| `DesktopExplorationComponent.onAddVisualContainer` / `onVisualConversion` | 193218 / 193962 | Criar chega pelo canal `bYR`; converter, pelo canal `nfc` | `insert_visual` / `pick_visual_type` |
| `addEmptyVisualContainer` | 301547 | Tipo padrão `columnChart` (colunas empilhadas) | `DEFAULT_NEW_VISUAL_TYPE` |
| `createVisualFromConfig` | 300845 | Insere em `section.visualContainers` e seleciona com `selectCanvasItem` (Single) | `insert_visual` → `select` |
| `J` / `getZIndexForNewCanvasItem` | 68526 | Posição inicial de tamanho zero; z = maior z + 1 (0 numa página vazia) | `insert_visual` |
| `getEmptyRawCanvasSpaces` + `LayoutInsertionHelper(150,150)` | 248712 / 295672 | Pega o primeiro espaço livre e limita a 300×300 (`Jr`/`Mb`, módulo 227946), com padding 10 (`b3`). Numa página vazia usa (100, 100, 300×300) | `new_visual_rect`, `empty_spaces` |
| `CanvasDisplayUtility.getAutoLayoutVisualVCHeader` | 68197 | Soma 0 ao y se o cabeçalho for estilizável (`useStylableHeader`) ou se o layout puder embutir o cabeçalho; senão soma `OJ` = 20 (módulo 227946) | `vc_header_offset`; opção "Cabeçalho estilizável" no canvas |
| `VisualTypesService.performSelectVisualTypeAction` | ~306462 | Com visual selecionado converte; sem seleção cria um visual novo | `pick_visual_type` |
| `VisualAuthoringCore.convert` | 59536 | Converte a partir de `conversionSourceContext`; destino sem dataRoles apaga a consulta; `objects` ficam | `convert_wells`, `conversion_source` |
| `addFieldToVisual` / `addFieldInRole` | 299197 / 299280 | O campo vai para `query.projections[role]`; se falhar, restaura a consulta anterior | `drop_into` |
| `persistProperties` (operações / serviço) | 300729 / 301857 | Grava em `singleVisual.objects`, zera `autoSelectVisualType` e avisa que a propriedade mudou | `persist` |
| `notifyVisualContainers` | 300517 | Canal `wl` (VisualEdit) → o visual atualiza | o canvas redesenha a partir do contêiner |
| `serializeVisualContainerConfig` / `serializeQueryProjections` | ~238016 / 238144 | `{name, layouts, singleVisual{visualType, projections{role:[{queryRef}]}, prototypeQuery, objects, vcObjects}}` | `serialize_container` / `deserialize_container` |

## Mover e redimensionar visuais no canvas
De novo: `core_target_open` no `PBIDesktop.exe` dá um programa .NET, e `native_strings_find "nudge"` acha 0 strings (evidência `ev_fe2f9c78…`). Arrastar, redimensionar e as setas ficam no script do relatório. Os endereços abaixo são linhas do `desktop.min.js` formatado.

| Função | Linha | Regra real | No app |
|---|---|---|---|
| `TransformElement` opções padrão | 69267 | `minWidth` e `minHeight` 15, `maxWidth` e `maxHeight` 10000; `interact.pointerMoveTolerance(5)` | `MIN_VISUAL_SIZE` = 15 (era 40, um palpite). O egui já espera alguns pixels antes de começar a arrastar |
| `TransformElement.attachKeyHandlers` | 69288–69349 | Seta move 1 px, com Shift 10 px. Ctrl+Shift+seta muda o tamanho em 1 px: ↓ e ← encolhem, ↑ e → aumentam; a origem anda 1 px conforme a paridade do novo tamanho, para manter o centro. Ctrl sozinho não faz nada. No fim, `restrictTo` mantém o visual dentro da página | `key_transform` |
| `CanvasLayoutController` (`onDragEnd` / `onNudge` / `onResizeEnd`) | 247035–247070 | Cada movimento passa por `getNormalizedPosition` → estratégia de layout → posição gravada no contêiner | soltar o mouse grava a posição na página (`sync_out`) |
| `ReportSettings` | 297531 | `snapToGrid` = false por padrão (Exibir > Ajustar à grade, 183548) | opção "Ajustar à grade", desligada ao abrir |
| Módulo 625970 `vI` | 307139 | `UnitLength` 96, `UnitDivisions` 12, ou seja, grade de 8 px | `GRID_UNIT_LENGTH` / `GRID_UNIT_DIVISIONS` |
| `DotGridLayoutStrategyService.getNearestUnscaledGridRect` / `getNearestUnscaledGridCoordinate` / `limitAdjustment` | 263106 / 263139 / 263128 | Os dois cantos arredondam para o ponto de grade mais próximo, `round(v/8)*8`; depois o retângulo é empurrado de volta para dentro dos limites | `snap_rect` (ao arrastar e redimensionar com a grade ligada) |
| `DotGridLayoutStrategyService.applyNudge` | 263084 | Passo = 96/12 = 8, ou 96 com Shift. Arredonda para baixo (← ↑) ou para cima (→ ↓); se já estiver na grade, anda um passo inteiro | `apply_nudge` |

## Arquivos (.pbix, .pbit, .pbip, .pbir, .pbids)
`core_target_open` no `PBIDesktop.exe` mostra um programa .NET só com IL. As regras de pacote ficam em `Microsoft.PowerBI.Packaging.dll`, lidas com o ILSpy. O app tem implementação própria dessas regras e não copia código da Microsoft.

| Classe / método | Regra real | No app |
|---|---|---|
| `PowerBIPackager` (partes) | Pacote OPC/ZIP. `/Version` é obrigatória, em UTF-16LE (`Encoding.Unicode`). `/DataModelSchema`, `/Report/Layout`, `/DiagramLayout` e `/Report/LinguisticSchema` também são UTF-16. `/Connections` é UTF-8. `/DataMashup` é binário (MS-QDEFF). `/DataModel` é ABF comprimido com XPress9 e gravado com `CompressionOption.NotCompressed`. `/SecurityBindings` usa DPAPI com entropia "DataExplorer Package Components" | `PART_RULES`, `Enc`, `decode_text` |
| `ValidVersions` / `CurrentVersion` | Versões válidas: 0.1 e de 1.0 a 1.36. Grava 1.28. Marcos: 1.19 (Settings e Metadata viram JSON), 1.29 ExternalDataset, 1.30 UnappliedChanges JSON, 1.31 DAX Query View, 1.32 relatório aprimorado (PBIR), 1.33 TMDL, 1.34 VerifiedAnswers, 1.35 e 1.36 Copilot | `valid_versions`, `CURRENT_VERSION`, `validate_version` |
| `PowerBIPackager.Validate` | Recusa um `<parte>.txt` (dano de antivírus, `KnownCorruption`). Sem `/Version` ou com versão inválida, falha. Versão maior que a conhecida gera `NewerFileVersionException`. `DataModel` e `DataModelSchema` juntos são proibidos, assim como `Layout` e `Report/definition` juntos. `docProps/custom.xml` pode ter no máximo 2 MB | `validate`, mostrado em "Problemas" |
| `PowerBIPackager.Save` | Ordem: Version, DataMashup, UnappliedChanges, DataModelSchema, DataModel, DiagramLayout, Layout, Settings, Metadata, LinguisticSchema, DiagramState, Connections, CustomVisuals, StaticResources, custom.xml, MobileState, DAXQueries, Exploration, TMDLScripts, Copilot, VerifiedAnswers, SecurityBindings. Com `includeData = false` (.pbit), tira o DataModel. Sem criptografador, tira o SecurityBindings. `RemoveUnusedParts` apaga Report/Document, Report/Exploration e Report/Pages. Depois de gravar, chama `Validate(stream)` | `save_rank`, `write_package`. O arquivo salvo passa de novo pela validação |
| `GetReportDocumentContent` | Procura o relatório em Document, depois Exploration, depois Layout | O app lê Layout ou `Report/definition` (PBIR). O formato antigo Document não é lido |
| `[Content_Types].xml` | Settings e Metadata têm `application/json` desde a 1.19; as outras partes ficam com tipo vazio | `content_types` mantém os Defaults e Overrides do original |
| `CommandLine.GetFileType` | Ordem: .xlsx (ExcelImporter procura uma parte terminada em `.data`), .pbit, autorecuperação `~$*.pbix`, .pbids (`ImportDataSourceFile`), .pbip, .pbir, .zip (diagnóstico), senão .pbix | `file_kind`, `FileKind::label` |
| `Files.AllPowerBIFilesFilter` | `*.pbix;*.pbit;*.pbip;*.pbir` | `OPEN_EXTENSIONS` (o app também abre .pbids, .xlsx e .zip) |
| `TemplateManager` | A descrição do modelo vai para `Metadata.FileDescription` | campo "Descrição do modelo (.pbit)" |
| `PBIProjectConstants` | `definition.pbir`, `report.json`, `model.bim`, `definition/*.tmdl`, `.platform` | `read_project`, `read_tmdl`, `pbir_pages` |
| TOM (DataModelSchema) | As consultas M ficam em `partitions[].source` com `type` "m" e em `model.expressions` | `read_model` junta tudo em "Consultas M" |

### Modo Deep: o DataModel (XPress9) no código nativo
`core_target_open` no `PBIDesktop.exe` dá de novo 0 funções nativas, e `native_strings_find "pbix"` dá 0 (evidências `ev_bfe195a4…` e `ev_270a6fdf…`). O código nativo do formato fica em duas DLLs ao lado dele.

| Arquivo · função (endereço) | O que o pseudocódigo mostra | No app |
|---|---|---|
| `msasxpress.dll` exporta `CompressInit` 0x1004010b0, `Compress` 0x100401030, `CompressClose` 0x100401090, `DecompressInit` 0x100401120, `Decompress` 0x1004010d0 e `DecompressClose` 0x100401100 | Memória com `malloc`/`free` (0x100401010 / 0x100401020); o contexto do compressor tem a marca 0x53E7C0DE. `Decompress` chama sub_100402f40, que recusa blocos menores que 9 bytes ou maiores que 0x10000 (64 KB). Se os tamanhos de entrada e saída forem iguais, o bloco está guardado sem compressão. Os laços rápidos param a 0x108 e 0xE8 bytes do fim (sub_100402ffa). Ou seja, é o Xpress clássico de 64 KB, não o XPress9 do DataModel (`ev_8bae0461…`, `ev_aeb573bc…`) | registrado aqui; não é usado no DataModel |
| `msmdsrv.exe` string 0x102e63750 "This backup was created using XPress9 compression.", usada por sub_10067bb50 (`CompressUsingXPress9`) e sub_10070e363 | É a assinatura no início do DataModel: 50 caracteres UTF-16 (100 bytes) | `ABF_XPRESS9_SIGNATURE` |
| `msmdsrv.exe` FUN_100681260 `DecompressSequentiallyCompressedXPress9Stream` | Pula 0x66 = 102 bytes de cabeçalho (`tamanho - 0x66`). Reserva 0x200000 (2 MB) para a página descomprimida e 0x400000 (4 MB) para a comprimida. Lê bloco a bloco até acabar o arquivo (`ev_6372ca1f…`) | `ABF_HEADER_BYTES`, `ABF_MAX_ORIG_BLOCK`, `ABF_MAX_COMPR_BLOCK` |
| `msmdsrv.exe` FUN_100714750 `ReadDecompressWritePage` | Cada bloco começa com 8 bytes: `uiOrigSize` (u32) e `uiComprSize` (u32), seguidos dos bytes comprimidos. Regra: `uiComprSize > 0 && uiComprSize <= 4 MB && uiOrigSize <= 2 MB`. Depois de descomprimir, exige `cbWritten == uiOrigSize` (`ev_5c2d0a8d…`) | `abf_blocks` percorre os blocos com essas regras e mostra quantos são e o tamanho do banco. Um bloco fora da regra aparece em "Problemas" |
| `msmdsrv.exe` configurações | `Feature\UseXPress9Compression`, `SkipXPress9CompressionSizeMB`, `ParallelizeXPress9Compression`, `ParallelizeXPress9CompressionThresholdMBs`; existe também uma variante multi-thread (FUN_100680dd0) | registrado aqui |

No `Relatório CXone.pbix` real, o app achou 2 blocos e um banco ABF de 4,0 MB, sem problemas.

Verificado: abrir e salvar de novo um .pbit real manteve os 54 visuais iguais (nome, tipo, posição, campos). Um .pbix real manteve 12 partes e a versão 1.28 sem problemas.

Limites conhecidos:
- Os blocos do `/DataModel` são lidos e conferidos, mas o XPress9 em si não é descomprimido. O decodificador fica dentro do `msmdsrv.exe`, chamado de FUN_100714750 via FUN_100649330, e não foi refeito. Num .pbix sem DataModelSchema, as tabelas vêm dos campos que os visuais usam.
- `/SecurityBindings` (DPAPI) é removido ao salvar.
- O app não grava ZIP64 (arquivos acima de 4 GB).
- Arquivos protegidos por rótulo de confidencialidade são recusados.
- Um DataModelSchema gerado pelo app não tem partições.
- O app não salva de volta em .pbip.
- Nenhum arquivo salvo pelo app foi aberto no Power BI real para conferir.

## Estimado
- O ajuste fino entre vizinhos (`getLayoutForNewVisualContainerWithRects`) e as preferências de papel na conversão foram simplificados.
- O formato de `prototypeQuery` e dos literais de `objects` segue a forma conhecida dos arquivos de relatório. O codificador real não foi lido.
- O texto da mensagem de falha ao importar tema no app é uma tradução própria. O texto real fica nos recursos .NET, que não foram extraídos.
- O app ignora acentos com uma tabela fixa de letras latinas. O original usa o `localeCompare` do idioma atual, que cobre todos os alfabetos.
- Visuais, temas e dados de exemplo da simulação são ilustrativos.
- O interior de `Microsoft.PowerBI.Modeling.Engine` (como o `RouteModelChangeAsync` grava pelo TOM) não foi descompilado.
