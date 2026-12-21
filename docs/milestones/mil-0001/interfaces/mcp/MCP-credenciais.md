# Cofre de credenciais — Rust

Decisão: Rust, SQLite/SQLCipher, AES-256-GCM, ML-KEM-1024 para encapsulamento de chaves e ML-DSA-87 para assinaturas. PQC ainda não implementada; não anunciar proteção pós-quântica até integração e testes. A chave local provisória deve ser substituída por gerenciamento de chaves separado, com chaves de dados por sessão e cofre, HKDF e envelopes versionados.

## Contratos MCP planejados

credential_create:
```yaml
session: s1
name: Conta comercial
origin: https://example.com
fields:
  - {name: username, object: e1}
  - {name: password, object: e2}
  - {name: tenant, object: e3}
```
Retorna status pending, code descartável, expires_at. Código não é chave criptográfica. Operador autorizado executa thalamus credential-register e informa código e valores sem eco. credential_list retorna id e nome, somente para sessão/origem autorizadas. credential_status retorna estado sem segredos. credential_apply recebe session, credential e mapeamento de nomes para IDs atuais; valida origem, frame, formulário e destino antes de preencher. Nunca devolver valores ao agente. Bloquear leitura, JavaScript, captura e tráfego que possam revelar segredos; negar quando não for possível garantir política. Credenciais compartilhadas sobrevivem ao fechamento de sessão; cópias e chaves de sessão são eliminadas. Hibernação global preserva checkpoints cifrados e gateway leve reativa core sob demanda.

## Incremento inicial

CLI local de solicitação, cadastro e listagem; não é servidor MCP. Requer diretório privado do operador, chave aleatória de 32 bytes em vault.key (permissão 0600), umask 077. Não usar em produção antes de separar chaves de banco e registros, verificar permissões no código, implementar autorização por sessão e origem real do navegador, PQC, proteção de memória, aplicação e testes. Não há integração Chromium neste incremento. Código de cadastro expira em dez minutos e é consumido em transação. A chave local provisória não deve ser distribuída. O operador deve conferir site e nome antes de informar valores.
