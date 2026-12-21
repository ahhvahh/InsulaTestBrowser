# MCP local — teste pelo terminal

Requer Rust/Cargo, compilador C, make, Perl e Python 3 (SQLCipher/OpenSSL compilados pelas dependências). Executar na raiz:

    cargo test
    bash scripts/test-mcp.sh

Servidor: cargo run -- mcp. Transporte stdio, uma mensagem JSON-RPC por linha, stdout reservado ao protocolo. Implementa subconjunto MCP 2025-06-18: initialize, notifications/initialized, ping, tools/list, tools/call. Referência: https://modelcontextprotocol.io/specification/2025-06-18/basic/transports

Ferramentas disponíveis: diagnostic_echo e diagnostic_status. Entrada query YAML, saída content text YAML. Não enviar segredos. Não exige vault.key. Não anuncia ferramentas de credenciais ou navegador enquanto autorização e adaptadores reais não existirem. O perfil YAML completo, cancelamento, negociação ampliada de versões, SDK oficial e testes de conformidade permanecem pendentes. Não é servidor de produção. Testes adicionados, execução não verificada.

Configuração genérica de cliente MCP stdio: command = caminho absoluto de target/debug/thalamus; args = ["mcp"].
