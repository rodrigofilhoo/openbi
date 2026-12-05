# Buckets de campos (dataRoles), condições e mapeamentos

## Esquema de um papel de dados
Este é o papel Category da fábrica cartesiana (módulo 452137, função `p`). Ele foi lido do código e só foi formatado:
```js
{ name: l.bl.category,              // "Category" (constante do módulo 815021: n = { category: "Category", series: "Series", y: "Y", ... })
  kind: o.Ts.Grouping,              // Grouping | Measure | GroupingOrMeasure
  displayName: D(i ? e ? "Visual_YAxis_Hyphen" : "Visual_XAxis_Hyphen" : "Role_DisplayName_Axis"),
  displayOrder: 1,
  description: D("Role_DisplayName_AxisDescription"),
  cartesianKind: o.Xk.X }           // eixo ao qual o bucket pertence
```
Campos que aparecem nos papéis:
- `requiredTypes`: tipos aceitos, ex. `[{ numeric: true }, { integer: true }]` em Y e Gradient.
- `joinPredicate: None`: em Gradient e Tooltips. Esses campos não entram na junção entre grupos; são valores extras.
- `disallowedWithVisualCalculations`: em Small multiples (Rows).

| kind | Significado | Onde aparece no painel |
|---|---|---|
| `Grouping` | Agrupamento (coluna categórica) | Eixo, Legenda, Linhas, Detalhes |
| `Measure` | Medida (valor agregado) | Valores, Dicas de ferramenta, Gradiente |
| `GroupingOrMeasure` | Agrupamento ou medida | Colunas da tabela, Valores da segmentação |

## Condições (quantos campos cada bucket aceita)
`conditions` é uma lista de alternativas. Cada alternativa diz quantos campos cada papel aceita (`min`/`max`), e vale o **primeiro mapeamento cujo conjunto de condições é satisfeito**. Exemplo real do gráfico de colunas (módulo 452137):
```js
// com Small multiples (Rows ≥ 1) → mapeamento matrix
[{ Rows: {min:1}, Series: {max:0} },
 { Rows: {min:1}, Series: {min:1,max:1}, Y: {max:1} },
 { Rows: {min:1}, Series: {min:1,max:1}, Y: {max:0} }]
// sem Small multiples → mapeamento categorical
[{ Rows: {max:0}, Series: {max:0}, Gradient: {max:0} },
 { Rows: {max:0}, Series: {min:1,max:1}, Y: {max:1}, Gradient: {max:0} },
 { Rows: {max:0}, Series: {max:0}, Y: {min:0,max:1}, Gradient: {max:1} }]
```
Na prática:
- A Legenda aceita **um** campo.
- Com Legenda, os Valores aceitam no máximo **uma** medida.
- O Gradiente (saturação de cor) só vale sem Legenda e com no máximo uma medida.

O mapeamento matrix usa `rows: Rows → Category`, `columns: Series` e `values: Y + Tooltips`, com `dataVolume: 6`. A redução de dados é `window` nas linhas e `top` nas categorias e séries.

## Visual por visual

### Gráfico de áreas (`areaChart`)
Módulo 965737, fábrica `k.Hx(false, true, e)`. Mapeamentos: categorical, matrix. Redução: `{ window: { count: s.zS } }`, `{ sample: {} }`, `{ top: {} }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Eixo (Axis) | `Category` | Grouping | 1 |  | eixo X · Campos para colocar no eixo horizontal ou vertical |
| Legenda (Legend) | `Series` | Grouping | o ? 4 : 2 |  | O campo categórico para mostrar para cor |
| Valores (Values) | `Y` | Measure | o ? 2 : 3 | `[{ numeric: true }, { integer: true }]` | eixo Y · Os valores numéricos para plotar |
| Valores secundários (Secondary values) | `Y2` | Measure | o ? 3 : 4 | `[{ numeric: true }, { integer: true }]` | eixo Y · Os valores numéricos para plotar |
| Múltiplos pequenos (Small multiples) | `Rows` | Grouping | 5 |  | Dividir o visual em múltiplos visuais menores com base nos campos selecionados |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure | 6 |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[ { Series: { max: 0 }, Rows: { min: 1 } }, { Series: { min: 1, max: 1 }, Y: { max: 1 }, Rows: { min: 1 } }, { Series: { min: 1, max: 1 }, Y: { max: 0 }, Rows: { min: 1 } } ]`
- `[ { Series: { max: 0 }, Rows: { max: 0 } }, { Series: { min: 1, max: 1 }, Y: { max: 1 }, Rows: { max: 0 } }, { Series: { min: 1, max: 1 }, Y: { max: 0 }, Rows: { max: 0 } } ]`
- `[ { Rows: { max: 0 }, Series: { max: 0 } }, { Rows: { max: 0 }, Series: { min: 1, max: 1 }, Y: { max: 1 }, Y2: { max: 0 } }, { Rows: { max: 0 }, Series: { min: 1, max: 1 }, Y: { max: 0 }, Y2: { max: 1 } } ]`
- `[{ Rows: { max: 0 }, Series: { max: 0 }, Category: { min: 1 }, Y: { min: 1, max: 1 }, Y2: { max: 0 } }]`

### Barras empilhadas (`barChart`)
Módulo 452137, fábrica `v.LH(true, true, false, e)`. Mapeamentos: categorical, matrix. Redução: `{ window: { count: s.zS } }`, `{ top: {} }`, `{ window: { count: 200 } }`, `{ top: { count: 60 } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Eixo (Axis) | `Category` | Grouping | 1 |  | eixo X · Campos para colocar no eixo horizontal ou vertical |
| Legenda (Legend) | `Series` | Grouping | i ? 3 : 2 |  | O campo categórico para mostrar para cor |
| Valores (Values) | `Y` | Measure | i ? 2 : 3 | `[{ numeric: true }, { integer: true }]` | eixo Y · fora da junção · Os valores numéricos para plotar |
| Saturação da cor (Color saturation) | `Gradient` | Measure | 4 | `[{ numeric: true }, { integer: true }]` | fora da junção · O valor usado para determinar a saturação dos pontos de dados |
| Múltiplos pequenos (Small multiples) | `Rows` | Grouping | 5 |  | Dividir o visual em múltiplos visuais menores com base nos campos selecionados |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure | 6 |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[ { Rows: { min: 1 }, Series: { max: 0 } }, { Rows: { min: 1 }, Series: { min: 1, max: 1 }, Y: { max: 1 } }, { Rows: { min: 1 }, Series: { min: 1, max: 1 }, Y: { max: 0 } } ]`
- `[ { Rows: { max: 0 }, Series: { max: 0 }, Gradient: { max: 0 } }, { Rows: { max: 0 }, Series: { min: 1, max: 1 }, Y: { max: 1 }, Gradient: { max: 0 } }, { Rows: { max: 0 }, Series: { max: 0 }, Y: { min: 0, max: 1 }, Gradient: { max: 1 } } ]`

### Segmentação (botões) (`advancedSlicerVisual`)
Módulo 737001, fábrica `u.LO(a.$F.Tile, e)`. Mapeamentos: matrix. Redução: `{ window: { count: 500 } }`, `{ window: { count: 100 } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Valor (Value) | `Values` | Grouping |  |  | O campo para exibir |
| Rótulo de destaque (Highlight label) | `Label` | Measure |  |  | Um rótulo ou medida alternativa para rotular itens de segmentação. Se um realce não produzir nenhum valor de rótulo para um item de segmentação de dados, esse item de segmentação de dados será desabilitado. |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure |  |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[{ Values: { min: 1, areHierarchicallyRelated: true, multiTableTupleFiltersSupported: true, suppressDrill: true } }]`
- `[{ Values: { max: 1, suppressDrill: true }, Label: { max: 1 } }]`

### Segmentação de lista (`listSlicer`)
Módulo 737001, fábrica `u.LO(a.$F.List, e)`. Mapeamentos: matrix. Redução: `{ window: { count: 500 } }`, `{ window: { count: 100 } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Valor (Value) | `Values` | Grouping |  |  | O campo para exibir |
| Rótulo de destaque (Highlight label) | `Label` | Measure |  |  | Um rótulo ou medida alternativa para rotular itens de segmentação. Se um realce não produzir nenhum valor de rótulo para um item de segmentação de dados, esse item de segmentação de dados será desabilitado. |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure |  |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[{ Values: { min: 1, areHierarchicallyRelated: true, multiTableTupleFiltersSupported: true, suppressDrill: true } }]`
- `[{ Values: { max: 1, suppressDrill: true }, Label: { max: 1 } }]`

### Segmentação de texto (`textSlicer`)
Módulo 761262, fábrica `j.qR(e)`. Mapeamentos: matrix. Redução: `{ window: { count: 100 } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Campo (Field) | `Values` | Grouping |  | `[ { text: true }, { numeric: true }, { integer: true } ]` | O campo para exibir |

Condições:
- `[{ Values: { min: 0, max: 1, suppressDrill: true } }]`

### Cartão (antigo) (`card`)
Módulo 11865, fábrica `g.t()`. Mapeamentos: single. Redução: —.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Campos (Fields) | `Values` | Measure |  |  | Os campos para exibir |

Condições:
- `[{ Values: { max: 1 } }]`

### Cartão (novo) (`cardVisual`)
Módulo 834805, fábrica `f.l$()`. Mapeamentos: matrix. Redução: `{ window: { count: (0, g.k3)(4, 4) } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Valor (Value) | `Data` | Measure | 0 |  |  |
| Categorias (Categories) | `Rows` | Grouping | 1 |  | Dividir o visual em múltiplos visuais menores com base nos campos selecionados |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure | 2 |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[{ Rows: { min: 0 } }, { Data: { min: 1 } }]`

### Cartão de várias linhas (`multiRowCard`)
Módulo 379016, fábrica `A.U()`. Mapeamentos: table. Redução: `{ window: {} }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Campos (Fields) | `Values` | GroupingOrMeasure |  |  | Os campos para exibir |

### Barras clusterizadas (`clusteredBarChart`)
Módulo 452137, fábrica `v.LH(true, false, false, e)`. Mapeamentos: categorical, matrix. Redução: `{ window: { count: s.zS } }`, `{ top: {} }`, `{ window: { count: 200 } }`, `{ top: { count: 60 } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Eixo (Axis) | `Category` | Grouping | 1 |  | eixo X · Campos para colocar no eixo horizontal ou vertical |
| Legenda (Legend) | `Series` | Grouping | i ? 3 : 2 |  | O campo categórico para mostrar para cor |
| Valores (Values) | `Y` | Measure | i ? 2 : 3 | `[{ numeric: true }, { integer: true }]` | eixo Y · fora da junção · Os valores numéricos para plotar |
| Saturação da cor (Color saturation) | `Gradient` | Measure | 4 | `[{ numeric: true }, { integer: true }]` | fora da junção · O valor usado para determinar a saturação dos pontos de dados |
| Múltiplos pequenos (Small multiples) | `Rows` | Grouping | 5 |  | Dividir o visual em múltiplos visuais menores com base nos campos selecionados |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure | 6 |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[ { Rows: { min: 1 }, Series: { max: 0 } }, { Rows: { min: 1 }, Series: { min: 1, max: 1 }, Y: { max: 1 } }, { Rows: { min: 1 }, Series: { min: 1, max: 1 }, Y: { max: 0 } } ]`
- `[ { Rows: { max: 0 }, Series: { max: 0 }, Gradient: { max: 0 } }, { Rows: { max: 0 }, Series: { min: 1, max: 1 }, Y: { max: 1 }, Gradient: { max: 0 } }, { Rows: { max: 0 }, Series: { max: 0 }, Y: { min: 0, max: 1 }, Gradient: { max: 1 } } ]`

### Colunas clusterizadas (`clusteredColumnChart`)
Módulo 452137, fábrica `v.LH(false, false, false, e)`. Mapeamentos: categorical, matrix. Redução: `{ window: { count: s.zS } }`, `{ top: {} }`, `{ window: { count: 200 } }`, `{ top: { count: 60 } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Eixo (Axis) | `Category` | Grouping | 1 |  | eixo X · Campos para colocar no eixo horizontal ou vertical |
| Legenda (Legend) | `Series` | Grouping | i ? 3 : 2 |  | O campo categórico para mostrar para cor |
| Valores (Values) | `Y` | Measure | i ? 2 : 3 | `[{ numeric: true }, { integer: true }]` | eixo Y · fora da junção · Os valores numéricos para plotar |
| Saturação da cor (Color saturation) | `Gradient` | Measure | 4 | `[{ numeric: true }, { integer: true }]` | fora da junção · O valor usado para determinar a saturação dos pontos de dados |
| Múltiplos pequenos (Small multiples) | `Rows` | Grouping | 5 |  | Dividir o visual em múltiplos visuais menores com base nos campos selecionados |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure | 6 |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[ { Rows: { min: 1 }, Series: { max: 0 } }, { Rows: { min: 1 }, Series: { min: 1, max: 1 }, Y: { max: 1 } }, { Rows: { min: 1 }, Series: { min: 1, max: 1 }, Y: { max: 0 } } ]`
- `[ { Rows: { max: 0 }, Series: { max: 0 }, Gradient: { max: 0 } }, { Rows: { max: 0 }, Series: { min: 1, max: 1 }, Y: { max: 1 }, Gradient: { max: 0 } }, { Rows: { max: 0 }, Series: { max: 0 }, Y: { min: 0, max: 1 }, Gradient: { max: 1 } } ]`

### Colunas empilhadas (`columnChart`)
Módulo 452137, fábrica `v.LH(false, true, false, e)`. Mapeamentos: categorical, matrix. Redução: `{ window: { count: s.zS } }`, `{ top: {} }`, `{ window: { count: 200 } }`, `{ top: { count: 60 } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Eixo (Axis) | `Category` | Grouping | 1 |  | eixo X · Campos para colocar no eixo horizontal ou vertical |
| Legenda (Legend) | `Series` | Grouping | i ? 3 : 2 |  | O campo categórico para mostrar para cor |
| Valores (Values) | `Y` | Measure | i ? 2 : 3 | `[{ numeric: true }, { integer: true }]` | eixo Y · fora da junção · Os valores numéricos para plotar |
| Saturação da cor (Color saturation) | `Gradient` | Measure | 4 | `[{ numeric: true }, { integer: true }]` | fora da junção · O valor usado para determinar a saturação dos pontos de dados |
| Múltiplos pequenos (Small multiples) | `Rows` | Grouping | 5 |  | Dividir o visual em múltiplos visuais menores com base nos campos selecionados |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure | 6 |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[ { Rows: { min: 1 }, Series: { max: 0 } }, { Rows: { min: 1 }, Series: { min: 1, max: 1 }, Y: { max: 1 } }, { Rows: { min: 1 }, Series: { min: 1, max: 1 }, Y: { max: 0 } } ]`
- `[ { Rows: { max: 0 }, Series: { max: 0 }, Gradient: { max: 0 } }, { Rows: { max: 0 }, Series: { min: 1, max: 1 }, Y: { max: 1 }, Gradient: { max: 0 } }, { Rows: { max: 0 }, Series: { max: 0 }, Y: { min: 0, max: 1 }, Gradient: { max: 1 } } ]`

### Rosca (`donutChart`)
Módulo 41027, fábrica `b.du(e)`. Mapeamentos: categorical. Redução: `{ top: {} }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Legenda (Legend) | `Category` | Grouping | 1 |  | O campo categórico para mostrar para cor |
| Detalhes (Details) | `Series` | Grouping | e?.useModernFormatPane ? 3 : 2 |  | Cada fatia é dividida por campo categórico |
| Valores (Values) | `Y` | Measure | e?.useModernFormatPane ? 2 : 3 | `[{ numeric: true }, { integer: true }]` | Os valores numéricos para plotar |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure | 4 |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[{ Category: { max: 1 }, Series: { max: 0 } }, { Category: { max: 1 }, Series: { min: 1, max: 1 }, Y: { max: 1 } }]`

### Funil (`funnel`)
Módulo 672323, fábrica `w.$w(e)`. Mapeamentos: categorical. Redução: `{ top: {} }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Grupo (Group) | `Category` | Grouping |  |  | Cada campo é uma etapa do funil |
| Valores (Values) | `Y` | Measure |  | `[{ numeric: true }, { integer: true }]` | Os valores numéricos para plotar |
| Saturação da cor (Color saturation) | `Gradient` | Measure |  | `[{ numeric: true }, { integer: true }]` | fora da junção · O valor usado para determinar a saturação dos pontos de dados |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure |  |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[{ Category: { max: 0 }, Gradient: { max: 0 } }, { Category: { max: 1 }, Y: { max: 1 }, Gradient: { max: 1 } }]`

### Gantt (`ganttChart`)
Módulo 139157, fábrica `T.Jr(e)`. Mapeamentos: matrix. Redução: `{ top: { count: 1e3 } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Tarefa (Task) | `Task` | Grouping |  |  | Nome ou rótulo da tarefa |
| Data de início (Start date) | `StartDate` | Measure |  | `[{ dateTime: true }, { numeric: true }]` | Data de início da tarefa |
| Data de término (End date) | `EndDate` | Measure |  | `[{ dateTime: true }, { numeric: true }]` | Data de término da tarefa |
| Categoria (Category) | `Category` | Grouping |  |  | Agrupamento por categoria para tarefas |
| Colunas (Columns) | `Columns` | Measure |  |  | Colunas adicionais a mostrar |
| Progresso (Progress) | `Progress` | Measure |  | `[{ numeric: true }]` | Percentual de progresso da tarefa |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure |  |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[{ Task: { min: 1, max: 1 }, Category: { max: 3 }, StartDate: { max: 1 }, EndDate: { max: 1 }, Progress: { max: 1 }, Columns: { max: 20 } }]`

### Medidor (`gauge`)
Módulo 300810, fábrica `M.uD()`. Mapeamentos: categorical. Redução: —.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Valor (Value) | `Y` | Measure |  | `[{ numeric: true }, { integer: true }]` | O valor numérico para plotar, também mostrado em dígitos no meio do visual |
| Valor mínimo (Minimum value) | `MinValue` | Measure |  | `[{ numeric: true }, { integer: true }]` | O valor usado para o início da escala |
| Valor máximo (Maximum value) | `MaxValue` | Measure |  | `[{ numeric: true }, { integer: true }]` | O valor usado para a extremidade da escala |
| Valor de destino (Target value) | `TargetValue` | Measure |  | `[{ numeric: true }, { integer: true }]` | O valor usado para o indicador de meta |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure |  |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[{ Y: { max: 1 }, MinValue: { max: 1 }, MaxValue: { max: 1 }, TargetValue: { max: 1 } }]`

### Barras 100% empilhadas (`hundredPercentStackedBarChart`)
Módulo 452137, fábrica `v.LH(true, true, false, e)`. Mapeamentos: categorical, matrix. Redução: `{ window: { count: s.zS } }`, `{ top: {} }`, `{ window: { count: 200 } }`, `{ top: { count: 60 } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Eixo (Axis) | `Category` | Grouping | 1 |  | eixo X · Campos para colocar no eixo horizontal ou vertical |
| Legenda (Legend) | `Series` | Grouping | i ? 3 : 2 |  | O campo categórico para mostrar para cor |
| Valores (Values) | `Y` | Measure | i ? 2 : 3 | `[{ numeric: true }, { integer: true }]` | eixo Y · fora da junção · Os valores numéricos para plotar |
| Saturação da cor (Color saturation) | `Gradient` | Measure | 4 | `[{ numeric: true }, { integer: true }]` | fora da junção · O valor usado para determinar a saturação dos pontos de dados |
| Múltiplos pequenos (Small multiples) | `Rows` | Grouping | 5 |  | Dividir o visual em múltiplos visuais menores com base nos campos selecionados |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure | 6 |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[ { Rows: { min: 1 }, Series: { max: 0 } }, { Rows: { min: 1 }, Series: { min: 1, max: 1 }, Y: { max: 1 } }, { Rows: { min: 1 }, Series: { min: 1, max: 1 }, Y: { max: 0 } } ]`
- `[ { Rows: { max: 0 }, Series: { max: 0 }, Gradient: { max: 0 } }, { Rows: { max: 0 }, Series: { min: 1, max: 1 }, Y: { max: 1 }, Gradient: { max: 0 } }, { Rows: { max: 0 }, Series: { max: 0 }, Y: { min: 0, max: 1 }, Gradient: { max: 1 } } ]`

### Colunas 100% empilhadas (`hundredPercentStackedColumnChart`)
Módulo 452137, fábrica `v.LH(false, true, false, e)`. Mapeamentos: categorical, matrix. Redução: `{ window: { count: s.zS } }`, `{ top: {} }`, `{ window: { count: 200 } }`, `{ top: { count: 60 } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Eixo (Axis) | `Category` | Grouping | 1 |  | eixo X · Campos para colocar no eixo horizontal ou vertical |
| Legenda (Legend) | `Series` | Grouping | i ? 3 : 2 |  | O campo categórico para mostrar para cor |
| Valores (Values) | `Y` | Measure | i ? 2 : 3 | `[{ numeric: true }, { integer: true }]` | eixo Y · fora da junção · Os valores numéricos para plotar |
| Saturação da cor (Color saturation) | `Gradient` | Measure | 4 | `[{ numeric: true }, { integer: true }]` | fora da junção · O valor usado para determinar a saturação dos pontos de dados |
| Múltiplos pequenos (Small multiples) | `Rows` | Grouping | 5 |  | Dividir o visual em múltiplos visuais menores com base nos campos selecionados |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure | 6 |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[ { Rows: { min: 1 }, Series: { max: 0 } }, { Rows: { min: 1 }, Series: { min: 1, max: 1 }, Y: { max: 1 } }, { Rows: { min: 1 }, Series: { min: 1, max: 1 }, Y: { max: 0 } } ]`
- `[ { Rows: { max: 0 }, Series: { max: 0 }, Gradient: { max: 0 } }, { Rows: { max: 0 }, Series: { min: 1, max: 1 }, Y: { max: 1 }, Gradient: { max: 0 } }, { Rows: { max: 0 }, Series: { max: 0 }, Y: { min: 0, max: 1 }, Gradient: { max: 1 } } ]`

### Áreas 100% empilhadas (`hundredPercentStackedAreaChart`)
Módulo 965737, fábrica `k.Hx(true, true, e)`. Mapeamentos: categorical, matrix. Redução: `{ window: { count: s.zS } }`, `{ sample: {} }`, `{ top: {} }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Eixo (Axis) | `Category` | Grouping | 1 |  | eixo X · Campos para colocar no eixo horizontal ou vertical |
| Legenda (Legend) | `Series` | Grouping | o ? 4 : 2 |  | O campo categórico para mostrar para cor |
| Valores (Values) | `Y` | Measure | o ? 2 : 3 | `[{ numeric: true }, { integer: true }]` | eixo Y · Os valores numéricos para plotar |
| Valores secundários (Secondary values) | `Y2` | Measure | o ? 3 : 4 | `[{ numeric: true }, { integer: true }]` | eixo Y · Os valores numéricos para plotar |
| Múltiplos pequenos (Small multiples) | `Rows` | Grouping | 5 |  | Dividir o visual em múltiplos visuais menores com base nos campos selecionados |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure | 6 |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[ { Series: { max: 0 }, Rows: { min: 1 } }, { Series: { min: 1, max: 1 }, Y: { max: 1 }, Rows: { min: 1 } }, { Series: { min: 1, max: 1 }, Y: { max: 0 }, Rows: { min: 1 } } ]`
- `[ { Series: { max: 0 }, Rows: { max: 0 } }, { Series: { min: 1, max: 1 }, Y: { max: 1 }, Rows: { max: 0 } }, { Series: { min: 1, max: 1 }, Y: { max: 0 }, Rows: { max: 0 } } ]`
- `[ { Rows: { max: 0 }, Series: { max: 0 } }, { Rows: { max: 0 }, Series: { min: 1, max: 1 }, Y: { max: 1 }, Y2: { max: 0 } }, { Rows: { max: 0 }, Series: { min: 1, max: 1 }, Y: { max: 0 }, Y2: { max: 1 } } ]`
- `[{ Rows: { max: 0 }, Series: { max: 0 }, Category: { min: 1 }, Y: { min: 1, max: 1 }, Y2: { max: 0 } }]`

### Faixa de opções (`ribbonChart`)
Módulo 452137, fábrica `v.LH(false, true, true, e)`. Mapeamentos: categorical, matrix. Redução: `{ window: { count: s.zS } }`, `{ top: {} }`, `{ window: { count: 200 } }`, `{ top: { count: 60 } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Eixo (Axis) | `Category` | Grouping | 1 |  | eixo X · Campos para colocar no eixo horizontal ou vertical |
| Legenda (Legend) | `Series` | Grouping | i ? 3 : 2 |  | O campo categórico para mostrar para cor |
| Valores (Values) | `Y` | Measure | i ? 2 : 3 | `[{ numeric: true }, { integer: true }]` | eixo Y · fora da junção · Os valores numéricos para plotar |
| Saturação da cor (Color saturation) | `Gradient` | Measure | 4 | `[{ numeric: true }, { integer: true }]` | fora da junção · O valor usado para determinar a saturação dos pontos de dados |
| Múltiplos pequenos (Small multiples) | `Rows` | Grouping | 5 |  | Dividir o visual em múltiplos visuais menores com base nos campos selecionados |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure | 6 |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[ { Rows: { min: 1 }, Series: { max: 0 } }, { Rows: { min: 1 }, Series: { min: 1, max: 1 }, Y: { max: 1 } }, { Rows: { min: 1 }, Series: { min: 1, max: 1 }, Y: { max: 0 } } ]`
- `[ { Rows: { max: 0 }, Series: { max: 0 }, Gradient: { max: 0 } }, { Rows: { max: 0 }, Series: { min: 1, max: 1 }, Y: { max: 1 }, Gradient: { max: 0 } }, { Rows: { max: 0 }, Series: { max: 0 }, Y: { min: 0, max: 1 }, Gradient: { max: 1 } } ]`

### Linhas (`lineChart`)
Módulo 965737, fábrica `k.Hx(false, false, e)`. Mapeamentos: categorical, matrix. Redução: `{ window: { count: s.zS } }`, `{ sample: {} }`, `{ top: {} }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Eixo (Axis) | `Category` | Grouping | 1 |  | eixo X · Campos para colocar no eixo horizontal ou vertical |
| Legenda (Legend) | `Series` | Grouping | o ? 4 : 2 |  | O campo categórico para mostrar para cor |
| Valores (Values) | `Y` | Measure | o ? 2 : 3 | `[{ numeric: true }, { integer: true }]` | eixo Y · Os valores numéricos para plotar |
| Valores secundários (Secondary values) | `Y2` | Measure | o ? 3 : 4 | `[{ numeric: true }, { integer: true }]` | eixo Y · Os valores numéricos para plotar |
| Múltiplos pequenos (Small multiples) | `Rows` | Grouping | 5 |  | Dividir o visual em múltiplos visuais menores com base nos campos selecionados |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure | 6 |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[ { Series: { max: 0 }, Rows: { min: 1 } }, { Series: { min: 1, max: 1 }, Y: { max: 1 }, Rows: { min: 1 } }, { Series: { min: 1, max: 1 }, Y: { max: 0 }, Rows: { min: 1 } } ]`
- `[ { Series: { max: 0 }, Rows: { max: 0 } }, { Series: { min: 1, max: 1 }, Y: { max: 1 }, Rows: { max: 0 } }, { Series: { min: 1, max: 1 }, Y: { max: 0 }, Rows: { max: 0 } } ]`
- `[ { Rows: { max: 0 }, Series: { max: 0 } }, { Rows: { max: 0 }, Series: { min: 1, max: 1 }, Y: { max: 1 }, Y2: { max: 0 } }, { Rows: { max: 0 }, Series: { min: 1, max: 1 }, Y: { max: 0 }, Y2: { max: 1 } } ]`
- `[{ Rows: { max: 0 }, Series: { max: 0 }, Category: { min: 1 }, Y: { min: 1, max: 1 }, Y2: { max: 0 } }]`

### Áreas empilhadas (`stackedAreaChart`)
Módulo 965737, fábrica `k.Hx(true, true, e)`. Mapeamentos: categorical, matrix. Redução: `{ window: { count: s.zS } }`, `{ sample: {} }`, `{ top: {} }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Eixo (Axis) | `Category` | Grouping | 1 |  | eixo X · Campos para colocar no eixo horizontal ou vertical |
| Legenda (Legend) | `Series` | Grouping | o ? 4 : 2 |  | O campo categórico para mostrar para cor |
| Valores (Values) | `Y` | Measure | o ? 2 : 3 | `[{ numeric: true }, { integer: true }]` | eixo Y · Os valores numéricos para plotar |
| Valores secundários (Secondary values) | `Y2` | Measure | o ? 3 : 4 | `[{ numeric: true }, { integer: true }]` | eixo Y · Os valores numéricos para plotar |
| Múltiplos pequenos (Small multiples) | `Rows` | Grouping | 5 |  | Dividir o visual em múltiplos visuais menores com base nos campos selecionados |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure | 6 |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[ { Series: { max: 0 }, Rows: { min: 1 } }, { Series: { min: 1, max: 1 }, Y: { max: 1 }, Rows: { min: 1 } }, { Series: { min: 1, max: 1 }, Y: { max: 0 }, Rows: { min: 1 } } ]`
- `[ { Series: { max: 0 }, Rows: { max: 0 } }, { Series: { min: 1, max: 1 }, Y: { max: 1 }, Rows: { max: 0 } }, { Series: { min: 1, max: 1 }, Y: { max: 0 }, Rows: { max: 0 } } ]`
- `[ { Rows: { max: 0 }, Series: { max: 0 } }, { Rows: { max: 0 }, Series: { min: 1, max: 1 }, Y: { max: 1 }, Y2: { max: 0 } }, { Rows: { max: 0 }, Series: { min: 1, max: 1 }, Y: { max: 0 }, Y2: { max: 1 } } ]`
- `[{ Rows: { max: 0 }, Series: { max: 0 }, Category: { min: 1 }, Y: { min: 1, max: 1 }, Y2: { max: 0 } }]`

### Linha e colunas empilhadas (`lineStackedColumnComboChart`)
Módulo 212933, fábrica `y.p(true, e)`. Mapeamentos: categorical. Redução: `{ window: { count: 200 } }`, `{ top: { count: 60 } }`, `{ window: { count: s.zS } }`, `{ sample: {} }`, `{ top: {} }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Eixo compartilhado (Shared axis) | `Category` | Grouping | 1 |  | eixo X · Campos para colocar no eixo horizontal |
| Série da coluna (Column series) | `Series` | Grouping | t?.useModernFormatPane ? 4 : 2 |  |  |
| Valores da coluna (Column values) | `Y` | Measure | t?.useModernFormatPane ? 2 : 3 | `[{ numeric: true }, { integer: true }]` | eixo Y · Os valores para plotar como colunas |
| Valores de linha (Line values) | `Y2` | Measure | t?.useModernFormatPane ? 3 : 4 | `[{ numeric: true }, { integer: true }]` | eixo Y · Os valores para plotar como linhas |
| Múltiplos pequenos (Small multiples) | `Rows` | Grouping | 5 |  | Dividir o visual em múltiplos visuais menores com base nos campos selecionados |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure | 6 |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[{ Series: { max: 0 }, Rows: { max: 0 } }, { Series: { min: 1, max: 1 }, Y: { max: 1 }, Rows: { max: 0 } }]`
- `[{ Series: { max: 0 }, Y2: { min: 1 }, Rows: { max: 0 } }, { Series: { min: 1, max: 1 }, Y: { max: 1 }, Y2: { min: 1 }, Rows: { max: 0 } }]`
- `[{ Series: { max: 0 }, Rows: { min: 1 } }]`
- `[{ Series: { min: 1, max: 1 }, Y: { max: 1 }, Rows: { min: 1 } }]`

### Linha e colunas clusterizadas (`lineClusteredColumnComboChart`)
Módulo 212933, fábrica `y.p(false, e)`. Mapeamentos: categorical. Redução: `{ window: { count: 200 } }`, `{ top: { count: 60 } }`, `{ window: { count: s.zS } }`, `{ sample: {} }`, `{ top: {} }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Eixo compartilhado (Shared axis) | `Category` | Grouping | 1 |  | eixo X · Campos para colocar no eixo horizontal |
| Série da coluna (Column series) | `Series` | Grouping | t?.useModernFormatPane ? 4 : 2 |  |  |
| Valores da coluna (Column values) | `Y` | Measure | t?.useModernFormatPane ? 2 : 3 | `[{ numeric: true }, { integer: true }]` | eixo Y · Os valores para plotar como colunas |
| Valores de linha (Line values) | `Y2` | Measure | t?.useModernFormatPane ? 3 : 4 | `[{ numeric: true }, { integer: true }]` | eixo Y · Os valores para plotar como linhas |
| Múltiplos pequenos (Small multiples) | `Rows` | Grouping | 5 |  | Dividir o visual em múltiplos visuais menores com base nos campos selecionados |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure | 6 |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[{ Series: { max: 0 }, Rows: { max: 0 } }, { Series: { min: 1, max: 1 }, Y: { max: 1 }, Rows: { max: 0 } }]`
- `[{ Series: { max: 0 }, Y2: { min: 1 }, Rows: { max: 0 } }, { Series: { min: 1, max: 1 }, Y: { max: 1 }, Y2: { min: 1 }, Rows: { max: 0 } }]`
- `[{ Series: { max: 0 }, Rows: { min: 1 } }]`
- `[{ Series: { min: 1, max: 1 }, Y: { max: 1 }, Rows: { min: 1 } }]`

### Mapa (`map`)
Módulo 645453, fábrica `I.$J(e)`. Mapeamentos: categorical, matrix. Redução: `{ top: {} }`, `{ overlappingPointsSample: {} }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Localização (Location) | `Category` | Grouping |  |  | Os locais para plotar |
| Legenda (Legend) | `Series` | Grouping |  |  | O campo categórico para mostrar para cor |
| Latitude (Latitude) | `Y` | GroupingOrMeasure |  |  | eixo Y · Usar para substituir a latitude dos locais |
| Longitude (Longitude) | `X` | GroupingOrMeasure |  |  | eixo X · Usar para substituir a longitude dos locais |
| Tamanho (Size) | `Size` | Measure |  | `[{ numeric: true }, { integer: true }]` | fora da junção · O valor usado para determinar a saturação dos pontos de dados |
| Saturação da cor (Color saturation) | `Gradient` | Measure |  | `[{ numeric: true }, { integer: true }]` | fora da junção · O valor usado para determinar a saturação dos pontos de dados |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure |  |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[ { Category: { min: 1 }, Series: { max: 1 }, X: { max: 1, kind: o.Ts.Measure }, Y: { max: 1, kind: o.Ts.Measure }, Size: { max: 1, min: 1 }, Gradient: { max: 0 } }, { Category: { min: 1 }, Series: { max: 1 }, X: { max: 1, min: 1, kind: o.Ts.Measure }, Y: { max: 1, kind: o.Ts.Measure }, Size: { max: 1 }, Gradient: { max: 0 } }, { Category: { min: 1 }, Series: { max: 1 }, X: { max: 1, kind: o.Ts.Me`
- `[{ Category: { max: 0 }, Series: { max: 1 }, X: { max: 1, kind: o.Ts.Grouping }, Y: { max: 1, kind: o.Ts.Grouping }, Size: { max: 1, min: 1 }, Gradient: { max: 0 } }, { Category: { max: 0 }, Series: { max: 0 }, X: { max: 1, kind: o.Ts.Grouping }, Y: { max: 1, kind: o.Ts.Grouping }, Size: { max: 1 }, Gradient: { max: 1 } }]`
- `[{ Category: { max: 1, min: 1 }, Series: { max: 1, min: 1 }, X: { max: 0 }, Y: { max: 0 }, Size: { max: 0 }, Gradient: { max: 0 }, Tooltips: { max: 0 } }]`
- `[{ Category: { max: 0 }, Series: { max: 1, min: 1 }, X: { max: 1, kind: o.Ts.Grouping }, Y: { max: 1, kind: o.Ts.Grouping }, Size: { max: 0 }, Gradient: { max: 0 }, Tooltips: {} }]`

### Mapa coroplético (`filledMap`)
Módulo 644649, fábrica `S.Vy(e)`. Mapeamentos: categorical, matrix. Redução: `{ top: {} }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Localização (Location) | `Category` | Grouping |  |  | Os locais para plotar |
| Legenda (Legend) | `Series` | Grouping |  |  | O campo categórico para mostrar para cor |
| Latitude (Latitude) | `Y` | Measure |  |  | Usar para substituir a latitude dos locais |
| Longitude (Longitude) | `X` | Measure |  | `[{ numeric: true }, { integer: true }]` | Usar para substituir a longitude dos locais |
| Saturação da cor (Color saturation) | `Size` | Measure |  | `[{ numeric: true }, { integer: true }]` | O valor usado para determinar a saturação dos pontos de dados |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure |  |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[{ Series: { max: 0 } }]`
- `[ { Category: {}, Series: { max: 1 }, X: { min: 1, max: 1 }, Y: { max: 1 }, Size: { max: 0 } }, { Category: {}, Series: { max: 1 }, X: { max: 1 }, Y: { min: 1, max: 1 }, Size: { max: 0 } }, { Category: {}, Series: { max: 1 }, X: { max: 1 }, Y: { max: 1 }, Size: { max: 0 }, Tooltips: { min: 1 } }, { Category: {}, Series: { max: 0 }, X: { max: 1 }, Y: { max: 1 }, Size: { max: 1 } } ]`
- `[{ Category: { max: 1 }, Series: { max: 1, min: 1 }, X: { max: 0 }, Y: { max: 0 }, Size: { max: 0 }, Tooltips: { max: 0 } }]`
- `[ { Category: { max: 1 }, Series: { max: 1, min: 1 }, X: { max: 0 }, Y: { max: 0 }, Size: { max: 0 }, Tooltips: { max: 0 } }, { Category: {}, Series: { max: 1 }, X: { min: 1, max: 1 }, Y: { max: 1 }, Size: { max: 0 } }, { Category: {}, Series: { max: 1 }, X: { max: 1 }, Y: { min: 1, max: 1 }, Size: { max: 0 } }, { Category: {}, Series: { max: 1 }, X: { max: 1 }, Y: { max: 1 }, Size: { max: 0 }, To`

### Azure Maps (`azureMap`)
Módulo 681626, fábrica `h.mD(e)`. Mapeamentos: matrix. Redução: `{ top: {} }`, `{ overlappingPointsSample: {} }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Localização (Location) | `Category` | Grouping |  |  | Os locais para plotar |
| Latitude (Latitude) | `Y` | GroupingOrMeasure |  |  | eixo Y · Usar para substituir a latitude dos locais |
| Longitude (Longitude) | `X` | GroupingOrMeasure |  |  | eixo X · Usar para substituir a longitude dos locais |
| Legenda (Legend) | `Series` | Grouping |  |  | O campo categórico para mostrar para cor |
| Tamanho (Size) | `Size` | Measure |  | `[{ numeric: true }, { integer: true }]` | fora da junção · A medida a ser usada para dimensionamento relativo de pontos de dados |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure |  |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |
| ID do Caminho (Path ID) | `PathID` | Grouping |  |  | Um grupo de pontos de dados de localização que pertencem ao mesmo caminho. |
| Ordem do Ponto (Point Order) | `PointOrder` | Grouping |  |  | A ordem dos pontos de dados em cada caminho. |

Condições:
- `[ { Category: { min: 1 }, Series: { max: 1 }, PathID: { max: 0 }, PointOrder: { max: 0 }, X: { min: 1, max: 1, kind: o.Ts.Measure }, Y: { max: 1, kind: o.Ts.Measure }, Size: { max: 1 } }, { Category: { min: 1 }, Series: { max: 1 }, PathID: { max: 0 }, PointOrder: { max: 0 }, X: { max: 1, kind: o.Ts.Measure }, Y: { min: 1, max: 1, kind: o.Ts.Measure }, Size: { max: 1 } }, { Category: { min: 1 }, Se`
- `[{ Category: { min: 1 }, Series: { max: 1, min: 1 }, PathID: { max: 0 }, PointOrder: { max: 0 }, X: { max: 0 }, Y: { max: 0 }, Size: { max: 0 }, Tooltips: { max: 0 } }]`
- `[{ Category: { max: 0 }, Series: { max: 1 }, PathID: { max: 0 }, PointOrder: { max: 0 }, X: { max: 1, kind: o.Ts.Grouping }, Y: { max: 1, kind: o.Ts.Grouping }, Size: { max: 1 } }]`
- `[{ Category: { min: 1 }, Series: { max: 1 }, PathID: { min: 1, max: 1 }, PointOrder: { max: 1 }, X: { max: 1, kind: o.Ts.Measure }, Y: { max: 1, kind: o.Ts.Measure }, Size: { max: 1 } }]`

### Mapa de formas (`shapeMap`)
Módulo 870732, fábrica `U.a(e)`. Mapeamentos: categorical. Redução: `{ top: {} }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Localização (Location) | `Category` | Grouping |  |  | Os locais para plotar |
| Legenda (Legend) | `Series` | Grouping |  |  | O campo categórico para mostrar para cor |
| Saturação da cor (Color saturation) | `Value` | Measure |  | `[{ numeric: true }, { integer: true }]` | O valor usado para determinar a saturação dos pontos de dados |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure |  |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[{ Series: { max: 0 } }]`
- `[{ Category: { min: 1, max: 1 }, Series: { min: 1, max: 1 }, Value: { max: 0 } }]`
- `[{ Category: { min: 0, max: 1 }, Series: { min: 0, max: 1 }, Value: { min: 0, max: 1 } }]`

### Treemap (`treemap`)
Módulo 466105, fábrica `Y.LX(e)`. Mapeamentos: categorical. Redução: `{ top: {} }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Grupo (Group) | `Group` | Grouping |  |  | Um retângulo de tamanho relativo é criado para cada valor neste campo |
| Detalhes (Details) | `Details` | Grouping |  |  |  |
| Valores (Values) | `Values` | Measure |  | `[{ numeric: true }, { integer: true }]` | Os valores numéricos para plotar |
| Saturação da cor (Color saturation) | `Gradient` | Measure |  | `[{ numeric: true }, { integer: true }]` | fora da junção · O valor usado para determinar a saturação dos pontos de dados |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure |  |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[{ Group: { max: 1 }, Details: { max: 0 }, Gradient: { max: 1 } }, { Group: { max: 1 }, Details: { min: 1, max: 1 }, Values: { max: 1 }, Gradient: { max: 0 } }]`

### Pizza (`pieChart`)
Módulo 41027, fábrica `b.du(e, true)`. Mapeamentos: categorical. Redução: `{ top: {} }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Legenda (Legend) | `Category` | Grouping | 1 |  | O campo categórico para mostrar para cor |
| Detalhes (Details) | `Series` | Grouping | e?.useModernFormatPane ? 3 : 2 |  | Cada fatia é dividida por campo categórico |
| Valores (Values) | `Y` | Measure | e?.useModernFormatPane ? 2 : 3 | `[{ numeric: true }, { integer: true }]` | Os valores numéricos para plotar |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure | 4 |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[{ Category: { max: 1 }, Series: { max: 0 } }, { Category: { max: 1 }, Series: { min: 1, max: 1 }, Y: { max: 1 } }]`

### Linha em tempo real (`realTimeLineChart`)
Módulo 901512, fábrica `local F`. Mapeamentos: categorical. Redução: `{ top: {} }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Eixo (Axis) | `Category` | Grouping |  | `[{ numeric: true }, { dateTime: true }]` | eixo X · Campos para colocar no eixo horizontal ou vertical |
| Legenda (Legend) | `Series` | Grouping |  |  | O campo categórico para mostrar para cor |
| Valores (Values) | `Y` | Measure |  | `[{ numeric: true }, { integer: true }]` | eixo Y · Os valores numéricos para plotar |

Condições:
- `[{ Category: { max: 1 }, Series: { max: 0 } }, { Category: { max: 1 }, Series: { min: 1, max: 1 }, Y: { max: 1 } }]`

### Dispersão (`scatterChart`)
Módulo 737, fábrica `R.X6(e)`. Mapeamentos: matrix. Redução: `{ overlappingPointsSample: {} }`, `{ bottom: { count: 5e3 } }`, `{ top: { count: 60 } }`, `{ sample: {} }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Detalhes (Details) | `Category` | Grouping | 1 |  | Um ponto é plotado para cada valor neste campo |
| Legenda (Legend) | `Series` | Grouping | t ? 4 : 2 |  | O campo categórico para mostrar para cor |
| Eixo X (X Axis) | `X` | GroupingOrMeasure | t ? 2 : 3 |  | eixo X · Valores para colocar no eixo horizontal |
| Eixo Y (Y Axis) | `Y` | GroupingOrMeasure | t ? 3 : 4 | `[{ numeric: true }, { integer: true }]` | eixo Y · Valores para colocar no eixo vertical |
| Tamanho (Size) | `Size` | Measure | 5 | `[{ numeric: true }, { integer: true }]` | fora da junção · A medida para usar para o dimensionamento da bolha relativa |
| Saturação da cor (Color saturation) | `Gradient` | Measure | 6 | `[{ numeric: true }, { integer: true }]` | fora da junção · O valor usado para determinar a saturação dos pontos de dados |
| Eixo de Reprodução (Play Axis) | `Play` | Grouping | 7 |  |  |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure | 8 |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[{ Category: { max: 1 }, Series: { max: 1 }, X: { max: 1, kind: r.Ts.Measure }, Y: { max: 1, kind: r.Ts.Measure }, Size: { max: 1 }, Gradient: { max: 0 }, Play: { max: 0 } }, { Category: { max: 1 }, Series: { max: 0 }, X: { max: 1, kind: r.Ts.Measure }, Y: { max: 1, kind: r.Ts.Measure }, Size: { max: 1 }, Gradient: { max: 1 }, Play: { max: 0 } }]`
- `[{ Category: { max: 1 }, Series: { max: 1 }, X: { max: 1, kind: r.Ts.Measure }, Y: { max: 1, kind: r.Ts.Measure }, Size: { max: 1 }, Gradient: { max: 0 }, Play: { min: 1, max: 1 } }]`
- `[ { Category: { max: 0 }, Series: { max: 1 }, X: { max: 1 }, Y: { max: 1 }, Size: { max: 0 }, Gradient: { max: 0 }, Play: { max: 0 } }, { Category: { max: 0 }, Series: { max: 0 }, X: { max: 1 }, Y: { max: 1 }, Size: { max: 0 }, Gradient: { max: 1 }, Play: { max: 0 } }, { Category: { max: 1 }, Series: { max: 1 }, X: { max: 1, kind: r.Ts.Measure }, Y: { max: 1, kind: r.Ts.Measure }, Size: { max: 0 }`
- `[{ Category: { max: 0 }, Series: { max: 1 }, X: { min: 1, kind: r.Ts.Grouping }, Y: { max: 1, kind: r.Ts.Measure }, Size: { max: 1 }, Gradient: { max: 0 }, Play: { max: 0 } }, { Category: { max: 0 }, Series: { max: 0 }, X: { min: 1, kind: r.Ts.Grouping }, Y: { max: 1, kind: r.Ts.Measure }, Size: { max: 1 }, Gradient: { max: 1 }, Play: { max: 0 } }]`

### Tabela (antiga) (`table`)
Módulo 901512, fábrica `inline`. Mapeamentos: table. Redução: `{ window: { count: 500 } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Valores (Values) | `Values` | GroupingOrMeasure |  |  |  |

Condições:
- `[{ Values: { min: 2 } }]`

### Tabela (`tableEx`)
Módulo 321312, fábrica `G.o(e)`. Mapeamentos: table. Redução: `{ window: { count: 500 } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Valores (Values) | `Values` | GroupingOrMeasure |  |  |  |

Condições:
- `[{ Values: { min: 2 } }]`

### Matriz (antiga) (`matrix`)
Módulo 39596, fábrica `s.w()`. Mapeamentos: matrix. Redução: `{ window: { count: 500 } }`, `{ top: { count: 100 } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Linhas (Rows) | `Rows` | Grouping |  |  | Os campos para usar em linhas |
| Colunas (Columns) | `Columns` | Grouping |  |  | Os campos para usar nas colunas |
| Valores (Values) | `Values` | Measure |  |  |  |

Condições:
- `[ { Rows: { max: 0 }, Columns: { max: 0 }, Values: { min: 1 } }, { Rows: { min: 1 }, Columns: { min: 0 }, Values: { min: 0 } }, { Rows: { min: 0 }, Columns: { min: 1 }, Values: { min: 0 } } ]`

### Matriz (`pivotTable`)
Módulo 377827, fábrica `O.h(e)`. Mapeamentos: matrix. Redução: `{ window: { count: 500 } }`, `{ top: { count: 100 } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Linhas (Rows) | `Rows` | Grouping |  |  | Os campos para usar em linhas |
| Colunas (Columns) | `Columns` | Grouping |  |  | Os campos para usar nas colunas |
| Valores (Values) | `Values` | Measure |  |  |  |

Condições:
- `[ { Rows: { max: 0 }, Columns: { max: 0 }, Values: { min: 1 } }, { Rows: { min: 1 }, Columns: { min: 0 }, Values: { min: 0 } }, { Rows: { min: 0 }, Columns: { min: 1 }, Values: { min: 0 } } ]`

### Tabela acessível (`accessibleTable`)
Módulo 901512, fábrica `local l`. Mapeamentos: matrix. Redução: `{ top: { count: 3e3 } }`, `{ top: { count: 100 } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Linhas (Rows) | `Rows` | Grouping |  |  | Os campos para usar em linhas |
| Colunas (Columns) | `Columns` | Grouping |  |  | Os campos para usar nas colunas |
| Valores (Values) | `Values` | Measure |  |  |  |

### Segmentação (`slicer`)
Módulo 695843, fábrica `H.ts(e)`. Mapeamentos: categorical, matrix. Redução: `{ window: {} }`, `{ window: { count: 500 } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Campo (Field) | `Values` | Grouping |  |  | O campo para exibir |

Condições:
- `[{ Values: { max: 1, suppressDrill: true } }]`
- `[{ Values: { min: 2, areHierarchicallyRelated: true, multiTableTupleFiltersSupported: true, suppressDrill: true } }]`

### Segmentação de filtro (`filterSlicer`)
Módulo 695843, fábrica `H.ts(e)`. Mapeamentos: categorical, matrix. Redução: `{ window: {} }`, `{ window: { count: 500 } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Campo (Field) | `Values` | Grouping |  |  | O campo para exibir |

Condições:
- `[{ Values: { max: 1, suppressDrill: true } }]`
- `[{ Values: { min: 2, areHierarchicallyRelated: true, multiTableTupleFiltersSupported: true, suppressDrill: true } }]`

### Cascata (`waterfallChart`)
Módulo 876433, fábrica `$.B(e)`. Mapeamentos: categorical, matrix. Redução: `{ top: {} }`, `{ window: { count: 30 } }`, `{ top: { count: 200 } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Categoria (Category) | `Category` | Grouping |  |  | Cada campo é um estágio na cascata |
| Divisão (Breakdown) | `Breakdown` | Grouping |  |  | Explorar alteração entre categorias de acordo com este campo |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure |  |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[{ Category: { max: 1 }, Y: { max: 1 }, Breakdown: { max: 0 } }]`
- `[{ Category: { max: 1 }, Y: { max: 1 }, Breakdown: { min: 1, max: 1 } }]`

### Mapa de calor (`heatMap`)
Módulo 645453, fábrica `I.$J(e)`. Mapeamentos: categorical, matrix. Redução: `{ top: {} }`, `{ overlappingPointsSample: {} }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Localização (Location) | `Category` | Grouping |  |  | Os locais para plotar |
| Legenda (Legend) | `Series` | Grouping |  |  | O campo categórico para mostrar para cor |
| Latitude (Latitude) | `Y` | GroupingOrMeasure |  |  | eixo Y · Usar para substituir a latitude dos locais |
| Longitude (Longitude) | `X` | GroupingOrMeasure |  |  | eixo X · Usar para substituir a longitude dos locais |
| Tamanho (Size) | `Size` | Measure |  | `[{ numeric: true }, { integer: true }]` | fora da junção · O valor usado para determinar a saturação dos pontos de dados |
| Saturação da cor (Color saturation) | `Gradient` | Measure |  | `[{ numeric: true }, { integer: true }]` | fora da junção · O valor usado para determinar a saturação dos pontos de dados |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure |  |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[ { Category: { min: 1 }, Series: { max: 1 }, X: { max: 1, kind: o.Ts.Measure }, Y: { max: 1, kind: o.Ts.Measure }, Size: { max: 1, min: 1 }, Gradient: { max: 0 } }, { Category: { min: 1 }, Series: { max: 1 }, X: { max: 1, min: 1, kind: o.Ts.Measure }, Y: { max: 1, kind: o.Ts.Measure }, Size: { max: 1 }, Gradient: { max: 0 } }, { Category: { min: 1 }, Series: { max: 1 }, X: { max: 1, kind: o.Ts.Me`
- `[{ Category: { max: 0 }, Series: { max: 1 }, X: { max: 1, kind: o.Ts.Grouping }, Y: { max: 1, kind: o.Ts.Grouping }, Size: { max: 1, min: 1 }, Gradient: { max: 0 } }, { Category: { max: 0 }, Series: { max: 0 }, X: { max: 1, kind: o.Ts.Grouping }, Y: { max: 1, kind: o.Ts.Grouping }, Size: { max: 1 }, Gradient: { max: 1 } }]`
- `[{ Category: { max: 1, min: 1 }, Series: { max: 1, min: 1 }, X: { max: 0 }, Y: { max: 0 }, Size: { max: 0 }, Gradient: { max: 0 }, Tooltips: { max: 0 } }]`
- `[{ Category: { max: 0 }, Series: { max: 1, min: 1 }, X: { max: 1, kind: o.Ts.Grouping }, Y: { max: 1, kind: o.Ts.Grouping }, Size: { max: 0 }, Gradient: { max: 0 }, Tooltips: {} }]`

### Visual R (`scriptVisual`)
Módulo 901512, fábrica `local B`. Mapeamentos: table, scriptResult. Redução: `{ top: {} }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Valores (Values) | `Values` | GroupingOrMeasure |  |  |  |

### Visual Python (`pythonVisual`)
Módulo 901512, fábrica `inline`. Mapeamentos: table, scriptResult. Redução: `{ top: {} }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Valores (Values) | `Values` | GroupingOrMeasure |  |  |  |

### KPI (`kpi`)
Módulo 837099, fábrica `x.Ve(e)`. Mapeamentos: categorical. Redução: `{ bottom: {} }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Indicador (Indicator) | `Indicator` | Measure |  | `[{ numeric: true }, { integer: true }]` | A medida de desempenho para plotar, mostrada como um número |
| Eixo da tendência (Trend axis) | `TrendLine` | Grouping |  |  | O período |
| Metas de destino (Target goals) | `Goal` | Measure |  | `[{ numeric: true }, { integer: true }]` | Campo contendo o número de destino |

Condições:
- `[{ Indicator: { max: 1 }, TrendLine: { max: 1 }, Goal: { max: 2 } }]`

### Principais influenciadores (`keyDriversVisual`)
Módulo 651297, fábrica `P.RH()`. Mapeamentos: table. Redução: `{ window: { count: 500 } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Explicar por (Explain by) | `ExplainBy` | GroupingOrMeasure |  |  | Campos a serem considerados como influenciadores para 'Analisar'. |
| Expandir por (Expand by) | `Details` | Grouping |  |  | Refine o nível no qual as medidas são avaliadas quando 'Analisar' é um campo resumido ou uma medida. Os campos 'Expandir por' nunca são considerados como influenciadores para 'Analisar'. |

Condições:
- `[{ Target: { min: 1, max: 1 } }]`

### Árvore de decomposição (`decompositionTreeVisual`)
Módulo 650834, fábrica `C.oo()`. Mapeamentos: matrix. Redução: —.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Explicar por (Explain by) | `ExplainBy` | Grouping |  |  | Campos pelos quais você deseja dividir a métrica 'Analisar'. |
| Dicas de ferramentas (Tooltips) | `Tooltips` | Measure |  |  | fora da junção · Adicione outros campos de dados que as pessoas poderão ver na dica de ferramenta ao passar o mouse sobre parte dessa visualização. |

Condições:
- `[{ Analyze: { max: 1 } }]`

### Relatório paginado (`rdlVisual`)
Módulo 127581, fábrica `V.px()`. Mapeamentos: table. Redução: `{ top: { count: 3e4 } }`.

| Bucket | Papel | Tipo | Ordem | Tipos exigidos | Observação |
|---|---|---|---|---|---|
| Parâmetros (Parameters) | `parameterValues` | GroupingOrMeasure |  |  | Adicionar um campo para associar aos parâmetros de relatório RDL |

Condições:
- `[{ parameterValues: { min: 0 } }]`
