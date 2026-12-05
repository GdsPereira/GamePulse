# GamePulse

**Otimizador em segundo plano para gamers no Windows 10/11**, construído em **Rust + Tauri v2** (~5 MB, portátil, sem instalador).

O GamePulse monitora **CPU, RAM, Disco, GPU/VRAM e Rede** de todos os processos em segundo plano enquanto você joga, contendo automaticamente o que estiver causando quedas de FPS (*1% lows* / *stuttering*) ou picos de ping — **sem nunca injetar código, ler memória ou alterar o processo do jogo**.

---

## Principais Recursos

- **Zero Intervenção no Jogo (100% seguro com Anti-Cheats):**
  - Nunca abre handles invasivos nem modifica o executável do jogo (compatível com **Vanguard, EasyAntiCheat, BattlEye e FACEIT**).
  - Detecta jogos automaticamente via catálogo embutido (+80 jogos populares como CS2, Valorant, LoL, Fortnite, Apex, GTA V, etc.), bibliotecas (Steam, Epic, Riot, Battle.net, Xbox, EA, Ubisoft, GOG), tela cheia Direct3D/sem bordas ou lista manual.
  - O jogo ativo, o processo da janela em foco, drivers de GPU/áudio, processos críticos do Windows e apps da whitelist (`discord.exe`, `obs64.exe`, `teamspeak3.exe`, `steam.exe`) são sempre intocáveis.
- **Contenção Inteligente de CPU & RAM:**
  - **CPUs Híbridas (Intel 12ª/13ª/14ª+):** detecta automaticamente **P-Cores** e **E-Cores**, movendo vilões de segundo plano para os **E-Cores** com prioridade `Below Normal` e **Efficiency Mode (`EcoQoS`)**.
  - **Smart RAM Trim:** enxuga memória ociosa apenas de apps parados em segundo plano na abertura do jogo ou acima do limite configurado (com intervalo mínimo de 90s para evitar *page-fault stuttering*).
  - **Plano de Energia:** ativa *Alto Desempenho* ao iniciar a partida e restaura o plano original ao fechar.
- **Monitoramento de GPU & VRAM (NVIDIA) + Roteamento Híbrido:**
  - Exibe uso da GPU, temperatura (`°C`), consumo (`W`), clock (`MHz`), VRAM usada e validação de **HAGS** e **Modo de Jogo do Windows**.
  - Identifica processos de fundo consumindo GPU/VRAM e permite forçar o jogo na **GPU Dedicada (dGPU)** ou enviar apps secundários para a **GPU Integrada (iGPU)** em 1 clique.
- **Rede, Latência & DNS:**
  - Gráfico ao vivo de **Ping, Jitter e Perda de Pacotes** em Rust puro.
  - **Testador & Trocador de DNS** integrado (Cloudflare, Google, Quad9 e OpenDNS).
  - Otimizações opcionais de sistema *(modo Administrador)*: **Policy QoS DSCP 46** para o jogo, pausa reversível de `BITS` / `DoSvc` (Windows Update), **MMCSS Network Unthrottle** e supressão opt-in de scan Wi-Fi.
- **Relatório Pós-Partida & Rollback Automático (`snapshot.json`):**
  - Ao fechar o jogo, restaura prioridades, afinidades, energia e serviços automaticamente e registra um ranking dos maiores vilões da sessão.
  - Se houver queda de energia ou reinício inesperado, restaura o sistema automaticamente na próxima abertura.
- **Bandeja Ultra-Leve:**
  - Ao fechar a janela no `[X]`, a interface gráfica (WebView2) é descarregada da memória e apenas o motor nativo em Rust continua rodando na bandeja do relógio.

---

## Como Instalar e Usar

Não precisa instalar nada — o GamePulse é um **executável portátil único**.

### 1. Baixar o executável
1. Acesse a página de **[Releases](https://github.com/GdsPereira/GamePulse/releases/latest)** deste repositório.
2. Em **Assets**, baixe o arquivo **`GamePulse.exe`** (e opcionalmente `SHA256SUMS.txt` para conferir a integridade).
3. Salve o `GamePulse.exe` em uma pasta fixa do seu PC (por exemplo, `C:\Games\GamePulse\GamePulse.exe`).

### 2. Primeira execução no Windows
- Dê um duplo clique em **`GamePulse.exe`**.
- **Aviso do Windows SmartScreen:** como o binário ainda é open source sem certificado comercial pago, o Windows pode mostrar a tela *"O Windows protegeu o computador"*. Clique em **Mais informações → Executar assim mesmo**.
- **Windows 11 com Controle Inteligente de Aplicativos (Smart App Control) ativado:** o Smart App Control bloqueia qualquer `.exe` sem certificado pago; para executar binários open source não assinados é necessário estar com ele desativado em *Segurança do Windows → Controle de aplicativos e navegadores*.

### 3. Configuração recomendada (leva 30 segundos)
1. **Modo Administrador (opcional, mas recomendado para Rede):** clique em **Elevar Admin** no canto superior direito para liberar *Policy QoS DSCP 46*, pausa automática de *Windows Update (`BITS`/`DoSvc`)*, *MMCSS* e troca de *DNS*.
2. **Rodar em segundo plano:** na aba **Regras & Segurança**, ative **Iniciar com o Windows (Minimizado)** se quiser que ele já abra direto na bandeja ao ligar o PC.
3. **Pronto:** feche a janela no `[X]` — ele ficará na bandeja do sistema esperando você abrir qualquer jogo.

---

## Compilar a partir do Código-Fonte

Requisitos no Windows 10/11 (x64):
- [Node.js 20+](https://nodejs.org/)
- [Rust (toolchain `stable-x86_64-pc-windows-msvc`)](https://rustup.rs/) + Visual Studio C++ Build Tools (com Windows 10/11 SDK)

```powershell
git clone https://github.com/GdsPereira/GamePulse.git
cd GamePulse
npm ci
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
npx tauri build --no-bundle
```

O executável compilado será gerado em `src-tauri\target\release\gamepulse.exe`.

---

## Assinatura Digital via CI/CD (GitHub Actions)

Todo push na branch `main` ou tag `v*` dispara o workflow [`.github/workflows/build-windows.yml`](.github/workflows/build-windows.yml), que executa os testes unitários, faz o build de release, roda o smoke-test (`GamePulse.exe --self-test`) e publica automaticamente os artefatos (e a **Release** em tags `v*`).

Caso queira ativar assinatura digital automática nos builds, configure os segredos em **Settings → Secrets and variables → Actions**:
- **Azure Trusted Signing:** `AZURE_TENANT_ID`, `AZURE_CLIENT_ID`, `AZURE_CLIENT_SECRET`, `AZURE_SIGNING_ENDPOINT`, `AZURE_SIGNING_ACCOUNT_NAME`, `AZURE_CERT_PROFILE_NAME`.
- **Certificado `.pfx`:** `WINDOWS_PFX_BASE64`, `WINDOWS_PFX_PASSWORD`.

---

## Licença

Distribuído sob a licença **MIT**. Veja o arquivo [LICENSE](LICENSE) para mais detalhes.
