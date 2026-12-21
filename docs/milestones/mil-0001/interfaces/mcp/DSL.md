# DSL declarativa baseada em YAML

Decisão de produto aprovada: entrada e saída de dados MCP em YAML, sem sintaxe proprietária. YAML é a sintaxe existente; os contratos de domínio definem o vocabulário. JSON-RPC permanece transporte, Go representação interna, Starlark execução e SQLite/arquivos persistência.

## Transporte

Cada ferramenta expõe inputSchema JSON Schema com objeto contendo query textual obrigatório. O servidor interpreta query como documento YAML e valida o contrato da ferramenta. Retorna YAML em content do tipo text; structuredContent opcional deve respeitar outputSchema se declarado. Erros de execução usam isError e código estável; erros de protocolo seguem MCP.

## Regras

Usar parser YAML existente em Go; perfil YAML 1.2 proposto. Rejeitar chaves duplicadas, tags customizadas, aliases, documentos múltiplos e campos desconhecidos; limitar tamanho, profundidade e quantidade de nós. Serializar strings externas com segurança; conteúdo web é dado não confiável, nunca comando. Validar tipos e ações, autorização e escopo de IDs. IDs opacos vinculados à sessão e documento; rejeitar obsoletos. Não expor segredos. Paginação, truncamento e proveniência explícitos quando aplicáveis. Tuplas compactas têm ordem definida por contrato. Não assumir economia de tokens sem benchmarks.

## Fluxo

LLM → MCP → parser YAML → validação → core Go → gerenciador de objetos → Chromium/CDP → normalização → serializador YAML → MCP → LLM.

Operações: web_navigate, web_search, web_read, web_update, web_action. Carregamento sob demanda, reconhecimento por DOM e acessibilidade, retorno de alterações observadas. Exemplos em [MCP-extracao.md](MCP-extracao.md). Demais ferramentas usam o mesmo padrão, contratos detalhados pendentes.

Referências: https://yaml.org/spec/1.2.2/ e https://modelcontextprotocol.io/specification/latest/server/tools . Implementação, escolha da biblioteca e testes ainda pendentes.

## Conteúdo visual

web_screenshot retorna metadados YAML e, quando solicitado e autorizado, bloco MCP image nativo com MIME e dados base64 no envelope de transporte, nunca dentro do YAML. Referências de artefatos continuam disponíveis. Ver [MCP-interacao.md](MCP-interacao.md).
