# Contratos de navegação orientada a objetos, extração e contexto

Padrão aprovado de comunicação: [DSL baseada em YAML](DSL.md). Exemplos ilustrativos; implementação pendente. Autorização por sessão e objeto, limites do servidor, cursores opacos vinculados a consulta e snapshot, origem e instante de coleta quando aplicável. Não expor credenciais. Downloads respeitam política de rede, redirects e limites. IDs ilustrativos.

## web_navigate

Entrada:

```yaml
session: s1
url: https://example.com
```

Saída:

```yaml
status: ok
page: p1
objects: {form: 1}
```

## web_search

Entrada:

```yaml
session: s1
search:
  type: form
```

Saída:

```yaml
count: 1
forms:
  - [f1, Pesquisa]
```

## web_read

Entrada:

```yaml
session: s1
read: f1
```

Saída:

```yaml
form: f1
children:
  - [e1, input, Produto]
  - [e2, combo, Categoria]
  - [e3, button, Pesquisar]
```

## web_read

Entrada:

```yaml
session: s1
read: e2
```

Saída:

```yaml
combo: e2
selected: all
options:
  all: Todas
  it: Informática
  el: Eletrônicos
```

## web_update

Entrada:

```yaml
session: s1
update:
  e1: Notebook
  e2: it
```

Saída:

```yaml
status: ok
updated:
  e1: Notebook
  e2: it
```

## web_update

Entrada:

```yaml
session: s1
update:
  e2: abc
```

Saída:

```yaml
status: error
code: OPTION_NOT_FOUND
id: e2
requested: abc
available: [all, it, el]
```

## web_action

Entrada:

```yaml
session: s1
action:
  click: e3
```

Saída:

```yaml
status: ok
created:
  - [t1, table, Resultados]
```

## web_read

Entrada:

```yaml
session: s1
read: t1
limit: 10
```

Saída:

```yaml
id: t1
columns: [Produto, Preço]
rows:
  - [Notebook, 2100]
currency: BRL
cursor: null
```

## web_screenshot

Entrada:

```yaml
session: s1
full_page: false
```

Saída:

```yaml
artifact_id: a1
mime_type: image/png
width: 1280
height: 720
```

## web_download

Entrada:

```yaml
session: s1
url: https://example.com/file.pdf
max_bytes: 10485760
```

Saída:

```yaml
artifact_id: a2
mime_type: application/pdf
size_bytes: 2048
```

## context_extract

Entrada:

```yaml
session: s1
query: preço
max_tokens: 500
```

Saída:

```yaml
text: 'Produto A: 10'
estimated_tokens: 6
truncated: false
```

## context_compress

Entrada:

```yaml
session: s1
artifact_id: a3
max_tokens: 500
```

Saída:

```yaml
text: 'Produto A: 10'
estimated_tokens: 6
truncated: false
```

## context_search

Entrada:

```yaml
session: s1
query: produto
limit: 10
```

Saída:

```yaml
items:
  - {source_id: a3, text: Produto A}
cursor: null
```

## context_diff

Entrada:

```yaml
session: s1
base_artifact_id: a3
target_artifact_id: a4
max_tokens: 500
```

Saída:

```yaml
changes:
  - {before: '10', after: '12'}
truncated: false
```

## context_stats

Entrada:

```yaml
session: s1
artifact_id: a3
```

Saída:

```yaml
bytes: 1200
estimated_tokens: 300
tokenizer: heuristic
```

## Comportamento

DOM e árvore de acessibilidade alimentam registro de objetos. IDs opacos vinculados à sessão e documento; validar existência e estado antes de agir, rejeitar IDs obsoletos. Search retorna referências; read identifica tipo e expande sob demanda, inclusive opções de combos dinâmicos com paginação. Tuplas de filhos: [id, type, label]. Update valida opções e confirma valores efetivamente aceitos; lote não é transação, reportar falhas parciais. Action verifica ações disponíveis e retorna alterações observadas, sem presumir sucesso de efeitos remotos. Conteúdo textual é objeto pesquisável e legível. Capturas e downloads retornam referências autorizadas. Preservar fontes, valores e unidades; não inventar conteúdo.

## Interação avançada

Os contratos de ações, JavaScript, coordenadas e imagens estão em [MCP-interacao.md](MCP-interacao.md). O parâmetro legado full_page de web_screenshot equivale a mode: full_page (true) ou viewport (false); não combinar ambos.
