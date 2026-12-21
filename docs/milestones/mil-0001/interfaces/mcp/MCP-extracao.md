# Contratos propostos de extração e contexto

Estado: proposta; exemplos ilustrativos, não schemas normativos. Entradas são parâmetros JSON Schema; saídas de dados para LLM usam TDL textual em content do tipo text. structuredContent é opcional; se outputSchema for declarado, deve corresponder ao structuredContent. Erros de execução usam isError e código estável; erros de protocolo seguem MCP. Toda operação exige autorização da sessão e dos artefatos. Limites impostos pelo servidor prevalecem. Cursores opacos, vinculados à consulta e snapshot; resultados truncados devem indicar continuação quando disponível. Metadados de origem (URL, instante, snapshot) acompanham conteúdo coletado. Tokens são estimativas salvo tokenizer explicitamente identificado. Não retornar senhas, cookies ou valores sensíveis de formulários. Downloads passam pela política de rede inclusive redirects, tamanho e tipo; artefatos não expõem caminhos locais. IDs ilustrativos.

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

Saída TDL:

```text
@tdl 0.1
@page session=s1
text "# Produto"
@stats estimated_tokens=4 truncated=false
@end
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

Saída TDL:

```text
@tdl 0.1
@links session=s1
link l1 "Detalhes" "https://example.com/item"
@cursor null
@end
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

Saída TDL:

```text
@tdl 0.1
@table t1
columns "Produto" | "Preço"
row "A" | "10"
@cursor null
@end
```

## web_forms

Entrada:

```json
{
  "session_id": "s1",
  "limit": 10
}
```

Saída TDL:

```text
@tdl 0.1
@form f1
input e1 type=search name="q" required=false
@cursor null
@end
```

## web_screenshot

Entrada:

```json
{
  "session_id": "s1",
  "full_page": false
}
```

Saída TDL:

```text
@tdl 0.1
@artifact a1
type "image/png"
size 1280x720
@end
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

Saída TDL:

```text
@tdl 0.1
@artifact a2
type "application/pdf"
bytes 2048
@end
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

Saída TDL:

```text
@tdl 0.1
@context query="preço"
text "Produto A: 10"
@stats estimated_tokens=6 truncated=false
@end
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

Saída TDL:

```text
@tdl 0.1
@context source=a3
text "Produto A: 10"
@stats estimated_tokens=6 truncated=false
@end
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

Saída TDL:

```text
@tdl 0.1
@search
match source=a3 "Produto A"
@cursor null
@end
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

Saída TDL:

```text
@tdl 0.1
@diff base=a3 target=a4
- "10"
+ "12"
@stats truncated=false
@end
```

## context_stats

Entrada:

```json
{
  "session_id": "s1",
  "artifact_id": "a3"
}
```

Saída TDL:

```text
@tdl 0.1
@stats source=a3 bytes=1200 estimated_tokens=300 tokenizer=heuristic
@end
```

## Pipeline

DOM renderizado → limpeza estrutural → segmentação → deduplicação → seleção por relevância → orçamento de tokens → serialização TDL. Preservar fontes, valores e unidades; não inventar conteúdo. Screenshots e downloads retornam referências, não bytes por padrão. A leitura posterior usa read_artifact com limites. Testes de fidelidade e economia de tokens pendentes.
