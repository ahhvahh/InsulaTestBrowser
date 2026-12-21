# thalamus-web-mcp

**Gateway inteligente de acesso à Web para LLMs via MCP, integrante do ecossistema A-bioma.**

**Situação:** planejamento arquitetural. Nenhuma implementação de navegador, contêiner, API ou banco foi comprovada neste repositório.

## Objetivo

Permitir que uma aplicação Go crie, controle e encerre sessões independentes de Chromium para navegar em sites, interagir com elementos de páginas e produzir screenshots. Cada sessão usará um contêiner descartável, um perfil próprio e limites de recursos. A prioridade é segurança e isolamento, não a velocidade de inicialização.

## Visão do produto

O projeto pretende oferecer sessões isoladas, gerenciamento de cookies e autenticação, controle de tráfego, extração estruturada e redução de tokens. A interface MCP e o adaptador Docker são propostas de evolução; Podman Rootless permanece a base arquitetural documentada até revisão formal.

## Tecnologias e responsabilidades

| Tecnologia | Papel |
| --- | --- |
| Go | Serviço orquestrador e interfaces de controle |
| Podman Rootless | Criação, inspeção e exclusão de contêineres independentes |
| Chromium | Navegação, automação, interação e screenshots dentro do contêiner |
| SQLite | Inventário de imagens, sessões, estados e retenção de artefatos |
| OCI | Imagens versionadas e reutilizáveis contendo Chromium |

O Chromium será distribuído na imagem OCI e **não precisa estar instalado no host**. O Podman, suas dependências e o suporte Linux a execução rootless continuam necessários.

## Recursos planejados

- Criar e encerrar sessões independentes, com viewport e resolução configuráveis.
- Navegar em URLs, interagir com elementos e capturar screenshots.
- Controlar Podman por socket Unix local, sem expor o socket administrativo ao navegador.
- Criar e reutilizar imagens OCI de Chromium com modos de versão `latest`, `pinned` e `cached`.
- Carregar `config.yaml` ao lado do executável ou na pasta indicada por `--config-dir`; centralizar banco SQLite, acesso, referências a credenciais e perfis de contêiner.
- Instanciar sessões a partir de imagem validada ou preparar um contêiner novo e salvar sua imagem para reutilização, sem capturar dados de navegação.
- Persistir estados mínimos em SQLite e reconciliar sessões com os contêineres reais após reinícios.
- Expirar perfis imediatamente após o encerramento e aplicar retenção configurável a screenshots, downloads, HTML/texto, logs e metadados.
- Catalogar artefatos por sessão em `/tmp/itb/{session_id}`, com `events.jsonl`, `result.json` (`session_id`, `steps`, `data`) e futura leitura por `artifact_id` em UDS. Diretórios permanecem privados; disponível a clientes autorizados, não ao público sem autenticação.
- Aplicar limites de recursos e políticas de acesso à rede; exigir sandbox Chromium funcional.

Contêineres compartilham o kernel Linux. Por isso, o nível de proteção **não equivale ao de uma VM**, e a compatibilidade do sandbox Chromium com Podman Rootless deverá ser testada.

## Documentação

Veja a [estrutura documental em revisão — MIL-0001](docs/milestones/mil-0001.md). Consulte [docs/README.md](docs/README.md) para navegar pelas propostas, especificação funcional e fluxo SDD 2.0. Os documentos anteriores permanecem como base legada. A referência de [configuração centralizada](docs/referencia/REF-001-configuracao.md) e a [interface de inicialização](docs/interfaces/terminal/INTF-TERM-001-inicializacao.md) detalham a descoberta do `config.yaml`.

## Licença

[Apache License 2.0](LICENSE). Componentes de terceiros, incluindo Chromium e dependências presentes nas imagens, mantêm suas próprias condições de licença.
