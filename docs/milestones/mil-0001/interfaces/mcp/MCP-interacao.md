# Interação avançada e captura visual

Estado: especificação aprovada para implementação; serviço ainda inexistente. Contratos YAML bidirecionais conforme DSL.md.

## Descoberta dinâmica

web_read retorna ações compatíveis com tipo, estado, visibilidade, permissões e contexto do objeto. Revalidar imediatamente antes de executar. IDs vinculados à sessão, documento e frame; rejeitar obsoletos. Não inferir que uma ação produziu efeito remoto apenas por despacho bem-sucedido.

Entrada:
```yaml
session: s1
read: e5
properties: [bounds, actions, visible]
```
Saída:
```yaml
id: e5
type: button
visible: true
enabled: true
bounds: {x: 120, y: 180, width: 140, height: 35, space: viewport_css}
actions: [click, double_click, hover, focus, screenshot]
```

| Tipo | Ações candidatas |
| --- | --- |
| Page | scroll, reload, back, forward, wait |
| Form | submit, reset |
| Input | click, focus, clear, hover, press_key |
| Combobox | open, close, select, hover |
| Checkbox | check, uncheck, toggle |
| Radio | select, click |
| Button, Link | click, double_click, hover |
| Image | click, hover, screenshot |
| Table, List | scroll, screenshot |
| Dialog | close, focus |
| Video | play, pause, seek, mute |
| Canvas | click, hover, drag, screenshot |
| HTML node | scroll_into_view, hover, screenshot |

screenshot é capacidade executada por web_screenshot; alteração de valores também pode usar web_update.

## web_action

Exemplos de entradas independentes:
```yaml
session: s1
action:
  hover: e5
```
```yaml
session: s1
action:
  click: e5
  button: left
  count: 1
```
```yaml
session: s1
action:
  click: {x: 420, y: 180, space: viewport_css}
  button: right
```
```yaml
session: s1
action:
  drag: {from: e5, to: e8}
```
```yaml
session: s1
action:
  press_key: Enter
```
Saída ilustrativa:
```yaml
status: ok
cursor: {x: 420, y: 180, space: viewport_css}
changes:
  created: [menu1]
```
Suportar move, scroll, double_click e teclado. Usar eventos CDP; para objeto, resolver geometria e verificar alvo visível e não obstruído. Coordenadas de mouse em CSS pixels do viewport principal; transformar frames e escala explicitamente. Não clicar silenciosamente em outro alvo. Serializar ações por sessão.

## web_execute

Invocação de função autorizada:
```yaml
session: s1
javascript:
  function: atualizarProdutos
  args: [informatica, 10]
  await: true
```
Código arbitrário (desabilitado por padrão):
```yaml
session: s1
javascript:
  code: |
    document.querySelectorAll('form').length
  timeout_ms: 5000
```
Saída ilustrativa:
```yaml
status: ok
result: 2
type: number
```
function e code são mutuamente exclusivos. Validar origem, frame, autorização, allowlist de funções, argumentos estruturados sem interpolação, prazo e tamanho do resultado. Funções existentes também podem executar código arbitrário indiretamente: allowlist não é sandbox. Bloquear execução em contextos com segredos acessíveis quando não for possível garantir isolamento; nunca expor APIs privilegiadas, cofre, CDP administrativo ou sistema operacional. Aplicar política de rede. Timeout não implica reversão de efeitos; reportar resultado indeterminado e não repetir automaticamente. Não retornar segredos nem objetos remotos irrestritos.

## web_screenshot

Modos full_page, viewport, object, region. Exemplos:
```yaml
session: s1
mode: region
region: {x: 120, y: 80, width: 400, height: 240, space: viewport_css}
format: png
```
```yaml
session: s1
mode: object
id: e5
padding: 10
format: png
```
Saída:
```yaml
status: ok
artifact_id: a1
mime_type: image/png
width: 400
height: 240
```
Metadados YAML mais bloco MCP image quando entrega visual autorizada; opcionalmente apenas referência. Dimensões retornadas são pixels reais da imagem, não CSS pixels. Região aceita viewport_css ou page_css, com conversão explícita para clip CDP. Validar limites, escala, dimensões, área e tamanho máximo; capturar objeto com geometria atual. Redigir áreas sensíveis antes de armazenar ou transmitir; negar captura quando proteção não puder ser garantida. Artefatos sujeitos à autorização e retenção.

## CDP e critérios de aceite

Runtime.evaluate/callFunctionOn; Input.dispatchMouseEvent/dispatchKeyEvent/insertText/dispatchDragEvent; DOM.getBoxModel; Page.captureScreenshot. Referências oficiais: https://chromedevtools.github.io/devtools-protocol/tot/Runtime/ , https://chromedevtools.github.io/devtools-protocol/tot/Input/ , https://chromedevtools.github.io/devtools-protocol/tot/DOM/ , https://chromedevtools.github.io/devtools-protocol/tot/Page/ .

Testar descoberta de ações em elementos desabilitados, hover com menu dinâmico, clique obstruído, frames e escala, drag, execução permitida e negada, timeout, resultado excessivo, captura regional e de objeto, MIME e dimensões, proteção de segredos, IDs obsoletos e isolamento entre sessões. Erros estáveis: ACTION_NOT_AVAILABLE, TARGET_OBSTRUCTED, STALE_OBJECT, EXECUTION_DENIED, EXECUTION_TIMEOUT, INVALID_REGION, CAPTURE_DENIED. Testes reais com Chromium pendentes.
