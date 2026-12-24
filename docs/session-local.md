# Sessões locais persistentes — protótipo de desenvolvimento

No desktop Debian com Podman rootless, Rust/Cargo e dependências de compilação do projeto:

    git pull origin main
    cargo test
    podman build -t localhost/thalamus-browser:dev containers/browser
    install -d -m 700 "$HOME/.local/share/thalamus"
    export THALAMUS_HOME="$HOME/.local/share/thalamus"
    cargo run -- session create investigativa --purpose "Teste de navegação"
    cargo run -- session list
    export THALAMUS_DEV_BROWSER=1
    cargo run -- session connect investigativa

O primeiro connect solicita uma senha VNC separada das credenciais de sites. Abra o URL local mostrado. O perfil Chromium fica no diretório privado sessions/investigativa/profile. Ctrl+C ou 600 segundos encerram o container e mantêm o perfil. Repetir connect recupera o perfil. Para acesso remoto de outro computador use túnel SSH conforme o comando mostrado; não exponha diretamente VNC, noVNC ou CDP. SSH precisa estar configurado no host. O link HTTP é apenas loopback; o túnel SSH fornece transporte criptografado. A senha VNC clássica não substitui SSH ou HTTPS.

    cargo run -- session inspect investigativa
    cargo run -- session hibernate investigativa
    cargo run -- session restore investigativa
    cargo run -- session close investigativa --confirm

Restore é alias de connect neste incremento; hibernate é parada manual (sem captura de heap). Close remove o perfil local e metadados, não garante apagamento físico nem exclusão de backups externos. O comando connect mantém um lock global durante a intervenção; sessões simultâneas, gateway, QR Code, autorização MCP, hibernação por inatividade real, criptografia do perfil e PQC ainda não implementados. Os 600 segundos são limite fixo de acesso, não temporizador de ociosidade. O limite provisório do container é 2 CPUs / 2 GiB. Use exclusivamente contas e dados fictícios: o perfil não é cifrado pela aplicação e a senha VNC é armazenada no formato clássico do x11vnc. O sandbox do Chromium não é desativado; compatibilidade com Podman rootless depende do host e ainda não foi testada. Não utilizar --no-sandbox. Não há acesso ao cofre pelo container. O armazenamento local é independente do laptop e Raspberry Pi. Testes de compilação, execução e persistência ainda pendentes.

Referências: https://github.com/novnc/noVNC e https://docs.podman.io/en/latest/markdown/podman-run.1.html.
