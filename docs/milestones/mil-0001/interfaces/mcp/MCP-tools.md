# Catálogo proposto de ferramentas MCP

Estado: proposta, não implementado. 41 ferramentas candidatas. MCP é adaptador de entrada; operações passam pelo core Go e portas existentes. Docker é adaptador candidato; decisão Podman Rootless vigente não é revogada. Contratos Starlark e UDS existentes permanecem independentes.

## Sessões

| Tool | Responsabilidade |
| --- | --- |
| `session_create` | Criar sessão isolada |
| `session_list` | Listar sessões autorizadas |
| `session_status` | Consultar estado |
| `session_reset` | Reiniciar perfil e ambiente |
| `session_close` | Encerrar sessão |

## Identidade

| Tool | Responsabilidade |
| --- | --- |
| `cookies_get` | Consultar metadados de cookies |
| `cookies_set` | Configurar cookies autorizados |
| `cookies_clear` | Limpar cookies |
| `profile_save` | Salvar perfil autorizado |
| `profile_load` | Restaurar perfil |

## Navegação

| Tool | Responsabilidade |
| --- | --- |
| `web_navigate` | Navegar URL |
| `web_back` | Voltar |
| `web_forward` | Avançar |
| `web_reload` | Recarregar |
| `web_inspect` | Inspecionar elementos |
| `web_interact` | Interagir com elementos |
| `web_wait` | Aguardar condição |

## Extração

| Tool | Responsabilidade |
| --- | --- |
| `web_extract` | Extrair conteúdo |
| `web_links` | Listar links |
| `web_tables` | Extrair tabelas |
| `web_forms` | Inspecionar formulários |
| `web_screenshot` | Capturar imagem |
| `web_download` | Baixar arquivo |

## Tráfego

| Tool | Responsabilidade |
| --- | --- |
| `traffic_configure` | Configurar políticas |
| `traffic_stats` | Consultar métricas |
| `traffic_pause` | Suspender novas requisições |
| `traffic_resume` | Retomar requisições |

## Contexto

| Tool | Responsabilidade |
| --- | --- |
| `context_extract` | Selecionar contexto relevante |
| `context_compress` | Deduplicar e compactar |
| `context_search` | Pesquisar conteúdo coletado |
| `context_diff` | Comparar versões |
| `context_stats` | Medir tamanho e tokens |

## Automação

| Tool | Responsabilidade |
| --- | --- |
| `validate_script` | Validar script |
| `run_script` | Executar script |
| `get_script_status` | Consultar execução |
| `cancel_script` | Cancelar execução |
| `get_script_results` | Obter resultados |

## Artefatos

| Tool | Responsabilidade |
| --- | --- |
| `list_artifacts` | Listar artefatos |
| `get_artifact_info` | Consultar metadados |
| `read_artifact` | Ler partes de artefato |
| `session_history` | Consultar histórico |

## Fluxo

```mermaid
sequenceDiagram
 participant L as Cliente MCP
 participant M as Adaptador MCP
 participant C as Core Go
 participant E as Ambiente OCI
 participant B as Chromium
 participant P as Persistência
 L->>M: session_create
 M->>C: Autorizar e provisionar
 C->>E: Criar ambiente isolado
 C->>P: Registrar sessão
 C-->>L: session_id via MCP
 L->>M: web_navigate
 M->>C: Validar políticas
 C->>B: Navegar
 L->>M: context_extract
 M->>C: Extrair e limitar contexto
 C->>B: Ler DOM
 C->>P: Catalogar resultado
 C-->>L: Dados estruturados via MCP
 L->>M: session_close
 M->>C: Encerrar
 C->>E: Remover ambiente
```

Autorização por sessão, limites de CPU/RAM/rede, proteção de credenciais, bloqueio de destinos internos por padrão e conteúdo web não confiável. Sem acesso direto ao socket administrativo. Desktop executa navegador e SQLite local; laptop recebe exportações persistentes; Raspberry Pi agenda e monitora. Limites quantitativos a validar.

Referências: [MCP Tools](https://modelcontextprotocol.io/specification/latest/server/tools), [Docker Engine](https://docs.docker.com/reference/api/engine/), [CDP](https://chromedevtools.github.io/devtools-protocol/).

[Contratos de extração](MCP-extracao.md).

## Formato de entrega

TDL é o padrão de representação de dados destinados à LLM; JSON-RPC permanece no transporte MCP. Consulte [TDL](TDL.md). As ferramentas de extração e contexto usam TDL; demais respostas de dados devem migrar conforme contratos específicos. Starlark permanece linguagem de execução.
