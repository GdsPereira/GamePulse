# GamePulse — Otimizador Gamer em Background (Windows)

O **GamePulse** é um aplicativo nativo para Windows 10/11 desenvolvido em **Rust + Tauri v2** para melhorar a estabilidade de FPS (*1% lows*) e reduzir latência/jitter de rede durante partidas — **sem nunca modificar ou injetar código no processo do jogo** (100% seguro para Vanguard, EasyAntiCheat e BattlEye).

---

## Arquitetura & Recursos

- **Zero Intervenção no Jogo (`GameWatcher` + `Whitelist`):** detecta jogos da Steam, Epic, Riot, Battle.net, Xbox, EA, Ubisoft, GOG, tela cheia D3D ou lista customizada sem abrir *handles* invasivos. Processos vitais do Windows, anti-cheats, drivers de GPU/áudio e apps de comunicação (`discord.exe`, `obs64.exe`, etc.) são intocáveis.
- **Contenção Híbrida P-Core / E-Core (`Topology` + `Governor`):** detecta automaticamente CPUs híbridas Intel (ex.: 13ª geração) e move vilões de fundo para os **E-Cores**, aplicando prioridade `Below Normal` + **Efficiency Mode (`EcoQoS`)**.
- **Smart RAM Trim:** enxuga memória ociosa apenas na abertura do jogo ou quando a RAM global ultrapassa o limite configurado (cooldown mínimo de 90s), evitando *micro-stuttering* por *page faults*.
- **Otimizador de Rede (`Network`):**
  - Telemetria contínua de **Ping, Jitter e Perda de Pacotes** em Rust puro.
  - Benchmark paralelo e aplicador de **DNS** (Cloudflare, Google, Quad9, OpenDNS).
  - **Policy QoS DSCP 46** para o executável do jogo, pausa reversível de `BITS` / `DoSvc`, ajuste **MMCSS** e supressão opt-in de scan Wi-Fi (recursos de sistema exigem modo Administrador).
- **Segurança & Rollback (`snapshot.json`):** salva o estado original antes de qualquer alteração e restaura tudo automaticamente ao fechar o jogo, ao sair ou após desligamento inesperado.
- **Modo Bandeja Ultra-Leve:** ao fechar a janela (`[X]`), o WebView2 é descarregado da memória e apenas o motor Rust continua na bandeja do sistema.

---

## Como Compilar e Baixar via GitHub Actions

1. Todo `push` na branch `main` ou tag `v*` (ex.: `git tag v0.1.0 && git push origin v0.1.0`) dispara o workflow [`.github/workflows/build-windows.yml`](.github/workflows/build-windows.yml) em `windows-latest`.
2. Para baixar o executável compilado:
   - Acesse a aba **Actions** no repositório → selecione a execução concluída → baixe o artefato **`GamePulse-Windows-x64`** (`GamePulse.exe`, `SHA256SUMS.txt` e `self_test_report.json`).
   - Em pushes de tag `v*`, o binário também é publicado automaticamente em **Releases**.

---

## Assinatura Digital na Nuvem (Windows 11 Smart App Control)

No Windows 11 com **Smart App Control (Controle Inteligente de Aplicativos)** ativado, executáveis sem assinatura digital confiável são bloqueados. O workflow suporta assinatura automática na nuvem caso você configure os segredos em **Settings → Secrets and variables → Actions**:

### Opção A — Azure Trusted Signing *(Recomendado para Smart App Control)*

| Secret | Descrição |
| :--- | :--- |
| `AZURE_TENANT_ID` | ID do Tenant no Microsoft Entra ID |
| `AZURE_CLIENT_ID` | Client ID do App Registration / Service Principal |
| `AZURE_CLIENT_SECRET` | Client Secret com permissão *Trusted Signing Certificate Profile Signer* |
| `AZURE_SIGNING_ENDPOINT` | URL regional do serviço (ex.: `https://eus.codesigning.azure.net`) |
| `AZURE_SIGNING_ACCOUNT_NAME` | Nome da conta de Trusted Signing no Azure |
| `AZURE_CERT_PROFILE_NAME` | Nome do Certificate Profile criado na conta |

### Opção B — Certificado `.pfx` (OV / EV Code Signing)

| Secret | Descrição |
| :--- | :--- |
| `WINDOWS_PFX_BASE64` | Conteúdo do arquivo `.pfx` codificado em Base64 |
| `WINDOWS_PFX_PASSWORD` | Senha do certificado `.pfx` |

> Se nenhum segredo de assinatura estiver cadastrado, o workflow gera o `GamePulse.exe` normalmente para testes e validação via `SHA256SUMS.txt`.
