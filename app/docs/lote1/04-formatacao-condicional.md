# Formatação condicional (botão fx)

Fonte: `scripts/desktop.conditional-formatting-dialog.min.js` (formatado em %TEMP%/pbi_fmt_js). Os nomes de classe estão como no código.

## Modos (enum `b`)
```js
b = { Gradient: "gradient", Conditional: "conditional", FieldValue: "fieldValue", DataBars: "dataBars" }
f = { Color, Icon, Text, WebUrl, Numeric, DateTime, DataBars, Boolean }   // tipo da propriedade formatada
```
`getPropertyType(descriptor)` usa a mesma ordem do código:
1. `fill.solid.color` → Color
2. `icon` → Icon
3. `dataBars` → DataBars
4. texto: WebUrl se `misc.webUrl`, senão Text
5. `numeric` → Numeric
6. `dateTime` → DateTime
7. `bool` → Boolean

Modos oferecidos (`createModeSelectOptions`):

| Tipo da propriedade | Modos (na ordem do menu) |
|---|---|
| Color | Escala de cores (Gradient), Regras (Conditional), Valor do campo (FieldValue) |
| Icon | Regras, Valor do campo |
| Text, WebUrl, Numeric, DateTime, Boolean | Valor do campo |
| DataBars | Barras de dados |

## Como o modo é reconhecido ao reabrir
O método do view model que monta o diálogo (trecho logo antes de `initializeMode`, linhas ~1662–1670 do arquivo formatado) olha a expressão salva na propriedade:
- é uma escala (`FillRule`) → **Gradient**; o campo de origem é `definition.input`
- é um conjunto de casos (`cases[]` com `condition`) → **Conditional**; o campo de origem é o lado esquerdo da primeira condição
- é uma referência direta a coluna, medida ou cálculo visual → **FieldValue**

Se não houver definição salva:
- Color num campo de texto abre em **Regras**.
- Os demais abrem no primeiro modo da lista.
- Ícones usam o layout e o alinhamento vertical padrão (`v.DH`, `v.Kv`).

## Escala de cores (GradientViewModel)
- **Cores iniciais:** vêm do tema, `dataColors.getGradientColors()`, isto é `minimum`/`center`/`maximum` do tema. No tema base CY26SU08: mínimo `#DEEFFF`, centro `#D9B300`, máximo `#118DFF`; valor nulo `#FF7F48`.
- **Pontos:** cada ponto (Mínimo, Centro, Máximo) pode ser `Number` (automático, o valor é limpo) ou um valor fixo. Ao trocar a opção, o valor salvo vira `undefined` (`onOptionChanged`).
- **Divergente:** `onDivergingChanged` liga o ponto central e redesenha a barra de gradiente.
- **Tipos de valor** (enum na linha 561): `Number`, `Percent`, `Text`.

## Regras (ConditionalViewModel)
- **Tipo de template:** `r.rY.Number` ou `r.rY.Text` (`determineRuleTemplateKind`). Cada caso é um `NumericCaseViewModel` ou um `TextCaseViewModel`.
- **Regra padrão de cor:** `createDefaultConditionalFillDefinition(campo, corMínimaDoTema, tipo)`.
- **Regra padrão de ícone:** `kG(campo, tipo)` com o conjunto de ícones `v.cy`.
- **Limites:** regras só aceitam Color e Icon; qualquer outro tipo dispara `assertFail("Rules support only Icons and Colors")`. O botão "inverter" usa `ConditionalFormattingDialog_RuleBased_RulesReverseValues_Color` ou `_Icon`.
- **Rótulos do editor de regras:** `ConditionalFormattingDialog_RuleBased_ConditionPrefix`, `...ConditionSeparator`, `...ConditionPostfix` e `...RulesAdd`. Uma condição inválida mostra `...ConditionError`.

## Barras de dados (DataBarsViewModel)
Criado com o tipo do campo de origem (`pw(originalSourceField, schema).type`) e com `disableAutoRange`.

## Onde a propriedade aceita fx
- No catálogo, a propriedade de cor dos dados é `dataPoint.fill`, tipo `fill.solid.color`.
- A saturação é `dataPoint.fillRule`, tipo `{ fillRule: {} }`, alimentada pelo bucket **Gradient**.
- Tabelas e matrizes usam `values.backColor`/`fontColor`, cuja descrição é `Visual_ConditionalFormatting_ColorScales_BackColor_Desc`.
