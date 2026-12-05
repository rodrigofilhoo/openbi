# Lote 1 — Criação de gráficos, buckets de campos e painel de formatação

Tudo aqui foi lido do código instalado em `C:\Program Files\Microsoft Power BI Desktop\bin`. Versão: PBIDesktop 2.157.1354.0 (26.08).

| Arquivo | Conteúdo |
|---|---|
| [01-catalogo-visuais.md](01-catalogo-visuais.md) | Os 59 tipos de visual nativos: fábrica de capabilities, módulo e linha |
| [02-buckets-dataroles.md](02-buckets-dataroles.md) | Como funcionam os campos/buckets (dataRoles), as condições e os mapeamentos de DataView, visual por visual |
| [03-painel-formatacao.md](03-painel-formatacao.md) | Estrutura do painel de formatação (objects → cartões → propriedades → tipos), visual por visual |
| [04-formatacao-condicional.md](04-formatacao-condicional.md) | Escala de cores, regras, valor do campo e barras de dados: modos, tipos e padrões |
| [05-temas-e-tokens.md](05-temas-e-tokens.md) | Esquema de tema (cores de dados, classes de texto, visualStyles), temas embutidos e tokens CSS da interface |
| [schemas/](schemas/) | Esquemas JSON observados: capabilities de um visual e tema de relatório |

## Fontes
- **Capabilities dos visuais:** `WebView2Resources/minerva/scripts/desktop.min.js`, formatado em 524.331 linhas. O catálogo fica no módulo webpack **901512**, objeto `K`, na linha 102596. Cada entrada chama uma fábrica `(opções) => { dataRoles, objects, dataViewMappings, ... }` num módulo próprio.
- **Textos:** `scripts/powerBIResources.js` (inglês) e `bin/pt-BR/Strings.resjson` (português), resolvidos pelas chaves `Role_DisplayName_*` e `Visual_*`.
- **Formatação condicional:** `scripts/desktop.conditional-formatting-dialog.min.js` (formatado).
- **Temas:** `sharedresources/BaseThemes/*.json` (40 versões) e `sharedresources/BuiltInThemes/*.json` (23 temas).
- **Tokens de UI:** `styles/reportServerHostModern.bundle.min.css` e `styles/desktop.material-theme.css`.

## Método
1. Um extrator lê o objeto `K` e segue cada fábrica até o módulo que a exporta.
2. Lê os `dataRoles` daquele módulo. Os nomes que são constantes (`l.bl.category`) são resolvidos até a string real ("Category").
3. Lê as `conditions`, os tipos de mapeamento e os algoritmos de redução de dados.
4. Lê os cartões de `objects`, seguindo os descritores compartilhados (`c.SP.*`, `c.rg.*`) e os `...spreads` condicionais. Cada propriedade sai com seu tipo.
5. Resultado: 59 visuais, 188 papéis de dados, 300 cartões de formatação e 2967 propriedades.

**Limites:**
- Em visuais cujo módulo contém mais de uma fábrica (ex.: o módulo cartesiano serve barras, colunas e faixa), os papéis e cartões são a **união** do módulo. Os parâmetros (`(0, v.LH)(true, true, false, e)`) decidem quais aparecem; eles estão listados por visual.
- `actionButton`, `shape`, `image`, `pageNavigator`, `bookmarkNavigator` e `textbox` não têm dataRoles no módulo da fábrica. Botões e formas recebem dados por outro caminho, a ser visto no lote 2.
- Spreads que dependem de variáveis em tempo de execução ficam marcados como não resolvidos no JSON.

Os dados completos, que o app também lê, estão em `app/data/visuals.json`.
