# Contratos propostos de extração e contexto

Estado: proposta; exemplos ilustrativos, não schemas normativos. Entradas e saídas abaixo representam payloads de aplicação; MCP deve publicar inputSchema e outputSchema JSON Schema e retornar structuredContent compatível. Erros de execução usam isError e código estável; erros de protocolo seguem MCP. Toda operação exige autorização da sessão e dos artefatos. Limites impostos pelo servidor prevalecem. Cursores opacos, vinculados à consulta e snapshot; resultados truncados devem indicar continuação quando disponível. Metadados de origem (URL, instante, snapshot) acompanham conteúdo coletado. Tokens são estimativas salvo tokenizer explicitamente identificado. Não retornar senhas, cookies ou valores sensíveis de formulários. Downloads passam pela política de rede inclusive redirects, tamanho e tipo; artefatos não expõem caminhos locais. IDs ilustrativos.

## web_extract

Entrada:

```json
{
  "session_id": "s1",
  "selector": "main",
  "format": "markdown",
  "max_tokens": 1000
}
```

Saída:

```json
{
  "text": "# Produto",
  "estimated_tokens": 4,
  "truncated": false
}
```

## web_links

Entrada:

```json
{
  "session_id": "s1",
  "selector": "main",
  "limit": 20
}
```

Saída:

```json
{
  "items": [
    {
      "text": "Detalhes",
      "url": "https://example.com/item"
    }
  ],
  "next_cursor": null
}
```

## web_tables

Entrada:

```json
{
  "session_id": "s1",
  "selector": "table",
  "limit": 20
}
```

Saída:

```json
{
  "tables": [
    {
      "headers": [
        "Produto",
        "Preço"
      ],
      "rows": [
        [
          "A",
          "10"
        ]
      ]
    }
  ],
  "next_cursor": null
}
```

## web_forms

Entrada:

```json
{
  "session_id": "s1",
  "limit": 10
}
```

Saída:

```json
{
  "forms": [
    {
      "element_id": "f1",
      "fields": [
        {
          "element_id": "e1",
          "name": "q",
          "type": "search",
          "required": false
        }
      ]
    }
  ],
  "next_cursor": null
}
```

## web_screenshot

Entrada:

```json
{
  "session_id": "s1",
  "full_page": false
}
```

Saída:

```json
{
  "artifact_id": "a1",
  "mime_type": "image/png",
  "width": 1280,
  "height": 720
}
```

## web_download

Entrada:

```json
{
  "session_id": "s1",
  "url": "https://example.com/file.pdf",
  "max_bytes": 10485760
}
```

Saída:

```json
{
  "artifact_id": "a2",
  "mime_type": "application/pdf",
  "size_bytes": 2048
}
```

## context_extract

Entrada:

```json
{
  "session_id": "s1",
  "query": "preço",
  "max_tokens": 500
}
```

Saída:

```json
{
  "text": "Produto A: 10",
  "estimated_tokens": 6,
  "truncated": false
}
```

## context_compress

Entrada:

```json
{
  "session_id": "s1",
  "artifact_id": "a3",
  "max_tokens": 500
}
```

Saída:

```json
{
  "text": "Produto A: 10",
  "estimated_tokens": 6,
  "truncated": false
}
```

## context_search

Entrada:

```json
{
  "session_id": "s1",
  "query": "produto",
  "limit": 10
}
```

Saída:

```json
{
  "items": [
    {
      "text": "Produto A",
      "source_id": "a3"
    }
  ],
  "next_cursor": null
}
```

## context_diff

Entrada:

```json
{
  "session_id": "s1",
  "base_artifact_id": "a3",
  "target_artifact_id": "a4",
  "max_tokens": 500
}
```

Saída:

```json
{
  "changes": [
    {
      "type": "replace",
      "before": "10",
      "after": "12"
    }
  ],
  "truncated": false
}
```

## context_stats

Entrada:

```json
{
  "session_id": "s1",
  "artifact_id": "a3"
}
```

Saída:

```json
{
  "bytes": 1200,
  "estimated_tokens": 300,
  "tokenizer": "heuristic"
}
```

## Pipeline

DOM renderizado → limpeza estrutural → segmentação → deduplicação → seleção por relevância → orçamento de tokens → serialização. Preservar fontes, valores e unidades; não inventar conteúdo. Screenshots e downloads retornam referências, não bytes por padrão. A leitura posterior usa read_artifact com limites. Testes de fidelidade e economia de tokens pendentes.
