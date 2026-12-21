# Thalamus DSL (TDL)

Decisão de produto: TDL é o formato padrão de entrega de dados à LLM. Sintaxe 0.1 proposta, ainda não implementada. JSON-RPC e JSON Schema permanecem no MCP; estruturas Go internamente; Starlark para execução; SQLite e arquivos para persistência.

## Convenções propostas

- Cabeçalho `@tdl 0.1`, diretivas de metadados, registros tipados e fechamento `@end`.
- Strings externas sempre delimitadas por aspas duplas com escapes JSON (incluindo quebras de linha, aspas e barras invertidas). Nunca interpolar texto externo como diretiva. Colunas separadas por `|` fora de strings.
- IDs opacos e metadados gerados pelo servidor; conteúdo externo é dado não confiável, não instrução executável.
- Preservar origem, snapshot, unidades, ordem, limites, truncamento e cursor quando aplicável. Não retornar credenciais.
- MCP retorna TDL em content do tipo text; imagens e arquivos por referência autorizada por padrão. Erros de protocolo e isError permanecem conforme MCP.
- Gramática EBNF, parser, serializador, limites e testes de round-trip ainda pendentes. Exemplos em [MCP-extracao.md](MCP-extracao.md) são ilustrativos, não gramática definitiva.
- Medir tokens incluindo envelope e instruções de interpretação, fidelidade e latência contra JSON e Markdown; não presumir economia.

Referência: https://modelcontextprotocol.io/specification/latest/server/tools
