# Temas de relatório e tokens de interface

## Tema base (`sharedresources/BaseThemes/CY26SU08.json`)
O Desktop guarda um tema base por versão (40 arquivos, de CY17SU10 a CY26SU08, mais as variantes Fluent2-*). O tema do usuário é aplicado por cima do base.

| Chave | Valor |
|---|---|
| `foreground` | `#252423` |
| `foregroundNeutralSecondary` | `#605E5C` |
| `foregroundNeutralTertiary` | `#B3B0AD` |
| `background` | `#FFFFFF` |
| `backgroundLight` | `#F3F2F1` |
| `backgroundNeutral` | `#C8C6C4` |
| `tableAccent` | `#118DFF` |
| `good` | `#9FD89F` |
| `neutral` | `#FDCFB4` |
| `bad` | `#EEACB2` |
| `maximum` | `#118DFF` |
| `center` | `#D9B300` |
| `minimum` | `#DEEFFF` |
| `null` | `#FF7F48` |
| `hyperlink` | `#0078d4` |

**dataColors** (41 cores, na ordem de atribuição às séries): `#118DFF` `#12239E` `#E66C37` `#6B007B` `#E044A7` `#744EC2` `#D9B300` `#D64550` `#197278` `#1AAB40` `#15C6F4` `#4092FF` `#FFA058` `#BE5DC9` `#F472D0` `#B5A1FF` `#C4A200` `#FF8080` `#00DBBC` `#5BD667` `#0091D5` `#4668C5` `#FF6300` `#99008A` `#EC008C` `#533285` `#99700A` `#FF4141` `#1F9A85` `#25891C` `#0057A2` `#002050` `#C94F0F` `#450F54` `#B60064` `#34124F` `#6A5A29` `#1AAB40` `#BA141A` `#0C3D37` `#0B511F`

**textClasses:**
- `callout`: DIN 24pt #252423
- `title`: DIN 12pt #252423
- `header`: Segoe UI Semibold 12pt #252423
- `label`: Segoe UI 10pt #252423

**visualStyles:** `visualStyles[visualType][styleName][cardName] = [ { propriedade: valor, $id? } ]`.
- Alvos no tema base: `*`, `scatterChart`, `lineChart`, `map`, `azureMap`, `pieChart`, `donutChart`, `pivotTable`, `multiRowCard`, `kpi`, `cardVisual`, `advancedSlicerVisual`, `listSlicer`, `slicer`, `waterfallChart`, `columnChart`, `clusteredColumnChart`, `hundredPercentStackedColumnChart`, `barChart`, `clusteredBarChart`, `hundredPercentStackedBarChart`, `areaChart`, `stackedAreaChart`, `lineClusteredColumnComboChart`, `lineStackedColumnComboChart`, `ribbonChart`, `hundredPercentStackedAreaChart`, `group`, `basicShape`, `shape`, `image`, `actionButton`, `pageNavigator`, `bookmarkNavigator`, `textbox`, `page`.
- O alvo `"*"` vale para todos os visuais. Trecho real:
```json
{
  "*": {
    "*": {
      "categoryAxis": [
        {
          "showAxisTitle": true,
          "gridlineStyle": "dotted",
          "concatenateLabels": false
        }
      ],
      "valueAxis": [
        {
          "showAxisTitle": true,
          "gridlineStyle": "dotted"
        }
      ],
      "spacing": [
        {
          "spaceAboveSubtitle": 2,
          "spaceAboveDivider": 16,
          "spaceAbovePlotArea": 16
        }
      ],
      "lineStyles": [
        {
          "strokeWidth": 3
        }
      ],
      "border": [
        {
          "width": 1
        }
      ]
    }
  }
}
```
Os nomes de cartão e propriedade em `visualStyles` são os mesmos de `objects` em [03-painel-formatacao.md](03-painel-formatacao.md). É assim que um tema muda o padrão do painel de formatação.

## Temas embutidos (`sharedresources/BuiltInThemes`)
| Arquivo | Nome | Primeiras cores | Fundo | Texto | Destaque de tabela |
|---|---|---|---|---|---|
| AccessibleCityPark.json | Accessible City park | `#59A33A` `#2D386D` `#AD8F21` `#7B1C25` `#5C97D2` `#661F89` | #FFFFFF | #111111 | #2D8509 |
| AccessibleDefault.json | CY23SU02 | `#118DFF` `#12239E` `#E66C37` `#6B007B` `#E645AB` `#4A2D75` | #FFFFFF | #131312 | #118DFF |
| AccessibleNeutral.json | Accessible Neutral | `#6B797C` `#362B2B` `#B08D72` `#40484A` `#86989C` `#5B3D35` | #FFFFFF | #24212E | #566164 |
| AccessibleOrchid.json | Accessible Orchid | `#364B59` `#C480A7` `#663466` `#6E98B5` `#67002E` `#5D8099` | #FFFFFF | #192229 | #BD3978 |
| AccessibleTidal.json | Accessible Tidal | `#0F3D6E` `#1F84FF` `#19423F` `#59A472` `#0F3A69` `#0E94FF` | #FFFFFF | #121212 | #4E9466 |
| Bloom.json | Bloom | `#8250C4` `#5ECBC8` `#438FFF` `#FF977E` `#EB5757` `#5B2071` |  |  | #8250C4 |
| CityPark.json | City Park | `#73B761` `#4A588A` `#ECC846` `#CD4C46` `#71AFE2` `#8D6FD1` | #FFFFFF | #070f25 | #0F1934 |
| Classroom.json | Classroom | `#4A8DDC` `#4C5D8A` `#F3C911` `#DC5B57` `#33AE81` `#95C8F0` | #FFFFFF | #070f25 | #0F1934 |
| ColorblindSafe.json | Colorblind Safe | `#074650` `#009292` `#fe6db6` `#feb5da` `#480091` `#b66dff` | #FFFFFF | #070f25 | #0F1934 |
| CopilotDefault.json | Copilot_Theme | `#118DFF` `#12239E` `#E044A7` `#6B007B` `#E66C37` `#744EC2` |  |  |  |
| Divergent.json | Divergent | `#B73A3A` `#EC5656` `#F28A90` `#F8BCBD` `#99E472` `#23C26F` | #F4F4F4 | #252423 | #B73A3A |
| Electric.json | Elektra | `#118DFF` `#750985` `#C83D95` `#FF985E` `#1DD5EE` `#42F7C0` | #FFFFFF | #070f25 | #0F1934 |
| Frontier.json | Frontier | `#426871` `#D2B04C` `#A3623A` `#C25A3D` `#C39B6A` `#016E51` | #F9F7F2 | #252423 | #426871 |
| HighContrast.json | High Contrast | `#107C10` `#002050` `#A80000` `#5C2D91` `#004B50` `#0078D7` | #FFFFFF | #070f25 | #0F1934 |
| Highrise.json | Highrise | `#499195` `#00ACFC` `#C4B07B` `#F18F49` `#326633` `#F1C716` |  |  | #499195 |
| Innovate.json | Innovate | `#70B0E0` `#FCB714` `#2878BD` `#0EB194` `#108372` `#AF916D` | #3a3a3a | #FFFFFF | #2878BD |
| NewExecutive.json | NewExecutive | `#3257A8` `#37A794` `#8B3D88` `#DD6B7F` `#6B91C9` `#F5C869` |  |  | #3257A8 |
| Solar.json | Solar | `#FFAC00` `#E87200` `#E13102` `#D3004C` `#EF008C` `#9B0065` |  |  | #FFAC00 |
| Storm.json | Storm | `#8BC7F7` `#46B3F3` `#009FEF` `#008CEE` `#0078ED` `#0050EB` |  |  | #8BC7F7 |
| Sunset.json | Sunset Lavender | `#B6B0FF` `#3049AD` `#FF994E` `#C83D95` `#FFBBED` `#42F9F9` | #FFFFFF | #070f25 | #0F1934 |
| Temperature.json | Temperature | `#262A76` `#234990` `#2F8AC3` `#26B0D2` `#FFC1CB` `#EB5559` |  |  | #262A76 |
| Tidal.json | Tidal | `#094782` `#0B72D7` `#098BF5` `#54B5FB` `#71C0A7` `#57B956` |  |  | #094782 |
| Twilight.json | Sunflower Twilight | `#F17925` `#004753` `#CCAA14` `#4B4C4E` `#D82C20` `#A3D0D4` | #FFFFFF | #070f25 | #0F1934 |

O esquema completo que valida um tema JSON está empacotado em `scripts/desktop.reportThemeSchema.json.min.js` (1,2 MB). A visão resumida está em [schemas/theme.observed.schema.json](schemas/theme.observed.schema.json).

## Tokens CSS da interface (`styles/reportServerHostModern.bundle.min.css`)
O CSS declara 1277 variáveis. Elas seguem a paleta neutra do Fluent e as sombras por profundidade:
| Variável | Valor |
|---|---|
| `--fluent-theme-neutral-primary-color` | `#323130` |
| `--fluent-theme-neutral-primary-hover-color` | `#232322` |
| `--fluent-theme-neutral-primary-alt-color` | `#3b3a39` |
| `--fluent-theme-neutral-mobile-color` | `#212121` |
| `--fluent-theme-neutral-dark-color` | `#201f1e` |
| `--fluent-theme-neutral-dark-alt-color` | `#333` |
| `--fluent-theme-neutral-dark-secondary-color` | `#33332d` |
| `--fluent-theme-neutral-secondary-color` | `#605e5c` |
| `--fluent-theme-neutral-secondary-alt-color` | `#767676` |
| `--fluent-theme-neutral-tertia-color` | `#a19f9d` |
| `--fluent-theme-neutral-tertiary-alt-color` | `#c8c6c4` |
| `--fluent-theme-neutral-quarter-color` | `#d2d0ce` |
| `--fluent-theme-neutral-quarter-alt-color` | `#e1dfdd` |
| `--fluent-theme-neutral-light-color` | `#edebe9` |
| `--fluent-theme-neutral-lighter-color` | `#f3f2f1` |
| `--fluent-theme-neutral-lighter-alt-color` | `#faf9f8` |
| `--fluent-theme-neutral-lighter-secondary-color` | `#e5e5e5` |
| `--fluent-theme-neutral-tertiary-color` | `#a19f9d` |
| `--neutral-dark-color` | `#212121` |
| `--neutral-primary-color` | `#333` |
| `--neutral-primary-color-alt` | `#444` |
| `--neutral-primary-color-alt2` | `#4a4a4a` |
| `--neutral-primary-color-alt3` | `#515151` |
| `--neutral-secondary-color` | `#666` |
| `--neutral-secondary-alt-color` | `#777` |
| `--neutral-secondary-alt-color2` | `#888` |
| `--neutral-secondary-alt-color3` | `#999` |
| `--neutral-tertiary-color` | `#a6a6a6` |
| `--neutral-tertiary-alt-color` | `#c8c8c8` |
| `--neutral-tertiary-alt-color2` | `#b7b7b7` |
| `--neutral-light-color` | `#eaeaea` |
| `--neutral-lighter-color` | `#f4f4f4` |
| `--neutral-color` | `#f2c80f` |
| `--data-color1` | `#01b8aa` |
| `--data-color2` | `#374649` |
| `--data-color3` | `#fd625e` |
| `--data-color4` | `#f2c80f` |
| `--data-color5` | `#5f6b6d` |
| `--data-color6` | `#8ad4eb` |
| `--data-color7` | `#fe9666` |
| `--data-color8` | `#a66999` |
| `--data-color9` | `#3599b8` |
| `--data-color10` | `#dfbfbf` |
| `--fluent-shadow-depth4` | `0 1.6px 3.6px 0 var(--fluent-shadow-color1),0 0.3px 0.9px 0 var(--fluent-shadow-color2)` |
| `--fluent-shadow-depth8` | `0 3.2px 7.2px 0 var(--fluent-shadow-color1),0 0.6px 1.8px 0 var(--fluent-shadow-color2)` |
| `--fluent-shadow-depth16` | `0 6.4px 14.4px 0 var(--fluent-shadow-color1),0 1.2px 3.6px 0 var(--fluent-shadow-color2)` |
| `--fluent-shadow-depth64` | `0 25.6px 57.6px 0 var(--fluent-shadow-color3),0 4.8px 14.4px 0 var(--fluent-shadow-color4)` |
| `--fluent-shadow-depth8-filter` | `drop-shadow(0 3.2px 7.2px var(--fluent-shadow-color1)) drop-shadow(0 0.6px 1.8px var(--flu` |
| `--sm-font-size-value` | `12` |
| `--md-font-size-value` | `14` |
| `--xs-font-size` | `10px` |
| `--sm-font-size` | `calc(var(--sm-font-size-value)*1px)` |
| `--md-font-size` | `calc(var(--md-font-size-value)*1px)` |
| `--globalColorBrand10` | `var(--tridentColor10)` |
| `--globalColorBrand20` | `var(--tridentColor20)` |
| `--globalColorBrand30` | `var(--tridentColor30)` |
| `--globalColorBrand40` | `var(--tridentColor40)` |
| `--globalColorBrand50` | `var(--tridentColor50)` |
| `--globalColorBrand60` | `var(--tridentColor60)` |
| `--globalColorBrand70` | `var(--tridentColor70)` |
| `--globalColorBrand80` | `var(--tridentColor80)` |
| `--globalColorBrand90` | `var(--tridentColor90)` |
| `--globalColorBrand100` | `var(--tridentColor100)` |
| `--globalColorBrand110` | `var(--tridentColor110)` |
| `--globalColorBrand120` | `var(--tridentColor120)` |
| `--globalColorBrand130` | `var(--tridentColor130)` |
| `--globalColorBrand140` | `var(--tridentColor140)` |
| `--globalColorBrand150` | `var(--tridentColor150)` |
| `--globalColorBrand160` | `var(--tridentColor160)` |
O Desktop usa ainda `styles/desktop.material-theme.css` (Angular Material) nos diálogos.
