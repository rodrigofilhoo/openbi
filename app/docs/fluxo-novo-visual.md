# Fluxo "Inserir > Novo visual" até editar, salvar e restaurar o visual

Fonte: `WebView2Resources/minerva/scripts/desktop.min.js`, formatado (as linhas citadas são do arquivo formatado). As classes e os métodos têm os nomes que estão no código; letras soltas como `_D.bYR` são aliases minificados de módulos. O código .NET não aparece neste fluxo: tudo acontece no relatório web (Angular) dentro do WebView2.

Legenda: **[C]** confirmado no código · **[I]** inferido · **[N]** não localizado.

## 1. Clique em "Novo visual"
- **[C]** `ExploreCanvasRibbonActor`, l. 183371: `bindButton("insertVisual", alwaysEnabled, …)` publica no canal `_D.bYR` o payload `{ visualType: undefined, telemetrySource: InsertVisualButton }`.
  - O botão está sempre habilitado.
  - O canal `bYR` está declarado na tabela de canais do módulo da l. 44462.
- **[C]** `DesktopExplorationComponent` (classe da l. 192668) faz a inscrição na l. 192836: `bYR → onAddVisualContainer` e `nfc → onVisualConversion`. Isto é, criar um visual e converter um visual chegam por canais diferentes.
- **[C]** `onAddVisualContainer` (l. 193218):
  1. chama `addVisualContainerToCanvas(payload, sections, exploreCanvas, dataSources, visualAuthoring, telemetry)` (objeto `re`, l. 68627, implementado em `K`, l. 68488);
  2. depois chama `showEnableScriptVisualDialogIfRequiredAsync`;
  3. por fim chama `actionAfterAddition`.
- **[C]** `K`:
  - Sem `expr` no payload (o caso do botão), chama `visualAuthoring.addEmptyVisualContainer(sections, exploreCanvas, visualType, position, shouldSummarize, …, startAuthoringAfterAddition)`.
  - Registra telemetria com a origem `InsertVisualButton` (tabela `Q`).

## 2. Criação do contêiner
- **[C]** `addEmptyVisualContainer` (`VisualAuthoringService`, l. 301547; versão de operações em `VisualAuthoringOperationsService`, l. 300275):
  - Começa com `singleVisual = { visualType: visualType ?? N.columnChart.name }`. Sem tipo, o visual novo é o **gráfico de colunas empilhadas** (`columnChart`).
  - Marca `autoSelectVisualType = true` só se o recurso `onObject` estiver ligado e a opção "sugerir visual" (`getSuggestVisualByDefault`) estiver ativa.
- **[C]** `getPositionForAddedVisual` (l. 300891): sem posição pedida, usa `E7` = `J` (l. 68526). O resultado é `{x:0, y:0, width:0, height:0, z: max(z)+1, tabOrder}`, ou seja, tamanho zero. O canvas resolve o tamanho depois (passo 3). O cálculo do z está em `Z`/`getZIndexForNewCanvasItem`.
- **[C]** `createVisualFromConfig` (l. 300845):
  1. monta o contêiner com `layouts = [{ id: layoutAtual, position }]`;
  2. copia `defaultDrillFilterOtherVisuals`;
  3. faz `section.visualContainers.push(p)` e o insere nos grupos;
  4. publica `T.OpD { visualName, startAuthoring }`;
  5. cria o view model do canvas (`Re.dv`);
  6. **seleciona o visual**: `selectCanvasItem(p, selectionService, Single, true)`.

## 3. Posição no canvas
- **[C]** `renderScaleForContainer` (l. 248663): se o contêiner não está posicionado (`!isPositioned`), pede `getEmptyRawCanvasSpaces()` e o move para lá (`moveCanvasItem`).
- **[C]** `getEmptyRawCanvasSpaces` (l. 248712):
  1. Calcula os espaços livres com `LayoutInsertionHelper(150, 150)` (l. 295775; classe na l. 295672): `getNonOverlapingRects` → `filterWithMinimumWidth` → `extendRect` → altura ≥ 150.
  2. Pega o primeiro espaço e limita ao máximo de `Jr`=300 de altura e `Mb`=300 de largura (módulo 227946).
  3. Soma o padding `b3`=10 em x e a altura do cabeçalho do visual (`getAutoLayoutVisualVCHeader`) em y. Desconta o padding nas duas bordas.
  4. Se já houver visuais posicionados, ajusta o retângulo entre os vizinhos com `getLayoutForNewVisualContainerWithRects` (l. 295492).
  5. Sem nenhum espaço livre — o que acontece numa página vazia, porque `getNonOverlapingRects([])` devolve `[]` — usa `DefaultVisualPosition = {x:100, y:100, width:300, height:300}` (l. 67904).
- **[C]** `CanvasDisplayUtility.getAutoLayoutVisualVCHeader` (l. 68197) devolve 0 com `visualContainerOptions.useStylableHeader` ligado ou se o layout puder embutir o cabeçalho (`canShowVisualContainerHeaderInset`); nos outros casos devolve `OJ` = 20 (módulo 227946).
- **[I]** As regras internas de `getLayoutForNewVisualContainerWithRects`, que encaixa o visual entre os vizinhos e exige 150×150 de mínimo, foram só parcialmente lidas.

## 4. Seleção e painéis
- **[C]** A seleção vive no `selectionService`, com `selectCanvasItem` e `unselectCanvasItem` no módulo `d.qN`. Com Ctrl, o clique alterna a seleção múltipla; um visual dentro de um grupo seleciona o grupo primeiro (`toggleSelectContainer`, l. 68641).
- **[C]** Os serviços leem sempre o visual selecionado: `M.qN.getSelectedVisual(selectionService)`, como em `sortFiltersByCurrentSortType`, e `getSelectedVisual()` em `performSelectVisualTypeAction`.
- **[C]** O estado de cada visual mora no próprio contêiner, em `config.singleVisual`:
  - `visualType`;
  - `query`, com as projeções por papel (`projections[role]`, `activeProjectionRefs`) e a definição `defn`;
  - `objects`, a formatação do visual;
  - `vcObjects`, a formatação do contêiner.
  - Trocar a seleção não copia nada: o painel passa a ler o `singleVisual` do outro contêiner.
- **[I]** O componente do painel Visualizações e Formatar que faz essa leitura (o binding Angular) não foi aberto. A conclusão vem de os serviços consultarem a seleção e de o estado estar no contêiner.

## 5. Escolher o tipo do visual
- **[C]** `VisualTypesService.performSelectVisualTypeAction` (classe na l. 306358; método perto da l. 306462):
  - Primeiro checa o consentimento para visuais confiáveis.
  - Com um visual selecionado e o tipo habilitado, publica `nfc { visualContainer, newVisualType, source }`, que é uma conversão.
  - Sem seleção, publica `bYR { visualType, telemetrySource: VisualTypeIconClicked, shouldSummarize: true, startAuthoringAfterAddition }`, que cria um visual novo.
- **[C]** A conversão segue `onVisualConversion` (l. 193962) → `VisualAuthoringOperationsService.convert` (l. 300535):
  - Mesmo tipo: nada muda.
  - Tipo de destino sem `dataRoles`: a consulta é apagada.
  - Caso contrário, chama `VisualAuthoringCore.convert` (l. 59536), que:
    - guarda `conversionSourceContext` (a consulta e o tipo originais) e sempre converte **a partir dele**, então A → B → A devolve os campos;
    - mantém a consulta quando as capabilities são idênticas;
    - remapeia por papel (`orderByRolePreferences`, `getExpressionRoleMappings`, `getConversionExprRoleList`);
    - ajusta seletores curinga (`convertRoleWildCardProperties`) e renomeia propriedades entre tabela e matriz (`upgradePivotTableProperties`).
  - Depois disso, `convert` refaz os filtros, aplica a ordenação padrão, limpa `autoSelectVisualType` e publica `fC4 { changedItems }`.
  - Por fim chama `notifyVisualContainers`.
  - `objects` não é apagado: a formatação acompanha o visual.
- **[C]** `setAggregate` e `removeAggregate` chamam `clearConversionSourceContext`.
- **[I]** Que adicionar ou remover um campo também limpe esse contexto.
- **[N]** As regras exatas de preferência de papel dentro de `getConversionExprRoleList`.

## 6. Associar campos aos buckets
- **[C]** `VisualAuthoringOperationsService.addFieldToVisual` (l. 299197):
  - Abre a atividade `UpdateField`.
  - Tenta, nesta ordem: `addHierarchyLevelToExistingHierarchiesInVisual`, `addExpressionToVisualWithoutAggregation`, `addExpressionToVisualForcingAggregation` e `addExpressionToVisual`.
  - O papel de destino vem de `query.getRoleNameForExpr` ou `getTargetRoleAndExpressionsForAdd`.
  - Se falhar, restaura a consulta anterior (`singleVisual.query = d`).
  - Arrastar para um bucket específico usa `addFieldInRole` (l. 299280).
- **[C]** A aceitação por papel (Grouping, Measure, `requiredTypes`) e as `conditions` são as do lote 1 (docs/lote1/02).

## 7. Painel Formatar visual
- **[C]** `VisualAuthoringService.persistProperties` (l. 301857):
  - Registra no desfazer como `"VisualContainerPersistProperties"`.
  - Chama `VisualAuthoringOperationsService.persistProperties` (l. 300729), que grava em `singleVisual.objects` validando contra `capabilities.objects` e zera `autoSelectVisualType`.
  - Junta a lista `propertiesChanged`, chama `persistSubject.next` e depois `raiseVisualContainerPropertiesChanged`.
  - Se a propriedade for o filtro de uma segmentação, atualiza os visuais afetados (`SlicerChange`).
- **[C]** As propriedades do contêiner (título, fundo, borda) vão para `persistVCProperties` → `vcObjects` (descritores `C.NN`) → `raiseVisualContainerChanged`.

## 8. Atualização do canvas
- **[C]** `notifyVisualContainers` (l. 300517) publica `T.wl { affectContainer, sourceLabelKey: VisualEdit, … }`. Campos e conversão chamam esse caminho; formatação usa `raiseVisualContainerPropertiesChanged`.
- **[N]** Qual componente assina `wl`, refaz a consulta DAX e redesenha o visual.

## 9. Salvar e restaurar
- **[C]** `Serializer.serializeVisualContainerConfig` (classe na l. 237713; método perto da l. 238016) grava:
  - `name`, `layouts` (cópia) e `singleVisual`;
  - dentro de `singleVisual`: `visualType`, `projections` (via `serializeQueryProjections`, l. 238144: `[{queryRef, active?, hidden?}]` por papel, descartando projeções sem select) e `prototypeQuery: serializeQuery(defn)`;
  - quando existem: `extensions`, `isDrillDisabled`, `autoSelectVisualType`, `queryFieldParametersByRole`, `expansionStates`, `columnProperties`, `showAllRoles`, `objects` (`serializeObjects`) e `vcObjects`.
  - Alguns tipos sobem a versão do relatório (ribbonChart, cardVisual etc.).
- **[I]** O formato interno de `prototypeQuery` (From/Select) e os literais de `objects`, como `{expr:{Literal:{Value:"true"}}}`, não foram lidos no codificador. O app usa a forma conhecida dos arquivos de relatório.
- **[N]** A gravação no arquivo .pbix pelo lado .NET não foi rastreada nesta investigação.

## O que o Open BI reproduz
| Comportamento | Origem | No app (visuals.rs) |
|---|---|---|
| "Novo visual" cria um `columnChart` vazio, entra na seção e fica selecionado | §1–2 | `VisualLab::insert_visual`; o botão da ribbon `insertVisual` chama o mesmo |
| Posição: página vazia → (100, 100, 300×300); depois, o primeiro espaço livre ≥150, limitado a 300×300, com padding 10, e z = máx + 1 | §3 | `empty_spaces`, `new_visual_rect` |
| Clicar num tipo: converte se houver seleção; cria se não houver | §5 | `pick_visual_type` |
| Conversão a partir do contexto original, mantendo a formatação | §5 | `convert_wells`, `Container::conversion_source` |
| Campos por papel, com aceitação e conditions | §6 | `drop_into`, que também limpa o contexto de conversão |
| Formatação em `objects` do próprio visual | §7 | `persist` |
| Estado por visual e painéis ligados à seleção | §4 | `Container` e `sel`; clicar ou arrastar no canvas |
| Salvar e restaurar no formato `config.singleVisual` | §9 | `serialize_container`, `deserialize_container`, botões "Salvar definição" e "Restaurar" (arquivo `open-bi-report.json`) |

Fora de escopo ou simplificado:
- o encaixe exato entre vizinhos;
- as preferências finas de papel na conversão;
- a consulta DAX real;
- grupos de visuais, seleção múltipla, desfazer e o formato .pbix.
