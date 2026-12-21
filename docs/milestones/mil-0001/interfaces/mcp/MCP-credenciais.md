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
Retorna status pending, code descartável, expires_at. Código não é chave criptográfica. Operador autorizado executa thalamus credential-register e informa código e valores sem eco. credential_list retorna id e nome, somente para sessão/origem autorizadas. credential_status retorna estado sem segredos. credential_apply recebe session, credential (UUID v7) e submit (ID atual do botão); resolve os nomes cadastrados dentro do formulário selecionado, valida origem real, frame, formulário e destino antes de descriptografar e preencher. Preenche e aciona o botão em uma operação exclusiva. IDs antigos permanecem legíveis no protótipo; novos cadastros usam UUID v7. Nunca devolver valores ao agente. Bloquear leitura, JavaScript, captura e tráfego que possam revelar segredos; negar quando não for possível garantir política. Credenciais compartilhadas sobrevivem ao fechamento de sessão; cópias e chaves de sessão são eliminadas. Hibernação global preserva checkpoints cifrados e gateway leve reativa core sob demanda.

## Incremento inicial

CLI local de solicitação, cadastro e listagem; não é servidor MCP. Requer diretório privado do operador, chave aleatória de 32 bytes em vault.key (permissão 0600), umask 077. Não usar em produção antes de separar chaves de banco e registros, verificar permissões no código, implementar autorização por sessão e origem real do navegador, PQC, proteção de memória, aplicação e testes. Não há integração Chromium neste incremento. Código de cadastro expira em dez minutos e é consumido em transação. A chave local provisória não deve ser distribuída. O operador deve conferir site e nome antes de informar valores.

## Segundo incremento — núcleo de aplicação

```yaml
session: s1
credential: 019b42a0-7c21-7000-8000-123456789abc
submit: e5
```

Resposta esperada:
```yaml
status: ok
filled: true
submitted: true
authentication: unverified
```

src/auth.rs implementa o fluxo interno com resolução por nome exato, rejeição de duplicidades, verificação de origem HTTPS da página, frame e ação, descriptografia autenticada somente após validação, buffers Zeroizing e resposta sem segredos. O adaptador real deverá obter o snapshot diretamente do Chromium, verificar autorização da sessão e credencial, manter bloqueio exclusivo, validar novamente antes de preencher e clicar e limpar campos em falhas. O indicador protected é um contrato interno, não uma garantia implementada de isolamento. Sites podem ler seus próprios campos por JavaScript; proteção contra sites maliciosos não é garantida. Não expor o método pelo MCP antes da implementação do adaptador e das políticas de inspeção e rede. A listagem CLI agora inclui nomes de campos; ainda não valida a sessão real. UUID v7 é identificador, não autorização. Se a submissão tiver efeito incerto, não repetir automaticamente. A expiração do cadastro também é revalidada depois da digitação.

Testes unitários com mock: sucesso, ausência de segredos na resposta, destino incorreto, campos duplicados, botão indisponível, contexto desprotegido e chave incorreta. Executar cargo test; testes ainda não executados. PQC, integração MCP/CDP, migração de chaves, isolamento de memória e hibernação permanecem pendentes. Referências: https://docs.rs/uuid/latest/uuid/struct.Uuid.html e https://docs.rs/zeroize/latest/zeroize/.
