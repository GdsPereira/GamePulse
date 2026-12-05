import { useState } from "react";
import { Plus, RotateCcw, Shield, X } from "lucide-react";
import type { AppConfig, DashboardSnapshot } from "../types";

interface Props {
  data: DashboardSnapshot;
  onUpdateConfig: (cfg: AppConfig) => void;
  onUpdateWhitelist: (exeName: string, add: boolean) => void;
  onAddGame: (exeName: string) => void;
  onRemoveGame: (exeName: string) => void;
  onFullRollback: () => void;
}

export function RulesSafetyTab({
  data,
  onUpdateConfig,
  onUpdateWhitelist,
  onAddGame,
  onRemoveGame,
  onFullRollback,
}: Props) {
  const [newWl, setNewWl] = useState("");
  const [newGame, setNewGame] = useState("");
  const cfg = data.config;

  const submitWl = () => {
    if (!newWl.trim()) return;
    onUpdateWhitelist(newWl.trim(), true);
    setNewWl("");
  };

  const submitGame = () => {
    if (!newGame.trim()) return;
    onAddGame(newGame.trim());
    setNewGame("");
  };

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 12 }}>
      <div className="grid-2">
        <div className="card" style={{ display: "flex", flexDirection: "column", gap: 10 }}>
          <div style={{ fontWeight: 700, fontSize: 14 }}>Motor de Contenção &amp; Energia</div>

          <div className="switch-row">
            <div>
              <div style={{ fontWeight: 600 }}>Contenção Automática em Partida</div>
              <div style={{ fontSize: 11, color: "var(--text-dim)" }}>
                Aplica EcoQoS, Prioridade Baixa e isola vilões nos E-Cores.
              </div>
            </div>
            <input
              type="checkbox"
              checked={cfg.auto_contain_enabled}
              onChange={(e) =>
                onUpdateConfig({ ...cfg, auto_contain_enabled: e.target.checked })
              }
            />
          </div>

          <div className="switch-row">
            <div>
              <div style={{ fontWeight: 600 }}>Smart RAM Trim (Processos Ociosos)</div>
              <div style={{ fontSize: 11, color: "var(--text-dim)" }}>
                Enxuga memória retida apenas na abertura do jogo ou acima do limite.
              </div>
            </div>
            <input
              type="checkbox"
              checked={cfg.smart_ram_trim}
              onChange={(e) => onUpdateConfig({ ...cfg, smart_ram_trim: e.target.checked })}
            />
          </div>

          <div className="switch-row">
            <div>
              <div style={{ fontWeight: 600 }}>Plano de Energia Alto Desempenho</div>
              <div style={{ fontSize: 11, color: "var(--text-dim)" }}>
                Ativa ao iniciar jogo e restaura plano original ao fechar.
              </div>
            </div>
            <input
              type="checkbox"
              checked={cfg.auto_power_plan}
              onChange={(e) => onUpdateConfig({ ...cfg, auto_power_plan: e.target.checked })}
            />
          </div>

          <div className="switch-row">
            <div>
              <div style={{ fontWeight: 600 }}>Iniciar com o Windows (Minimizado)</div>
              <div style={{ fontSize: 11, color: "var(--text-dim)" }}>
                Abre direto na bandeja consumindo ~5 MB de RAM.
              </div>
            </div>
            <input
              type="checkbox"
              checked={cfg.run_at_startup}
              onChange={(e) => onUpdateConfig({ ...cfg, run_at_startup: e.target.checked })}
            />
          </div>
        </div>

        <div className="card" style={{ display: "flex", flexDirection: "column", gap: 12 }}>
          <div style={{ fontWeight: 700, fontSize: 14 }}>Sensibilidade dos Gatilhos</div>

          <div>
            <div style={{ display: "flex", justifyContent: "space-between", fontSize: 12 }}>
              <span>Gatilho de CPU por Processo</span>
              <span className="mono">{cfg.cpu_threshold_pct.toFixed(0)}%</span>
            </div>
            <input
              type="range"
              min={2}
              max={25}
              step={1}
              value={cfg.cpu_threshold_pct}
              onChange={(e) =>
                onUpdateConfig({ ...cfg, cpu_threshold_pct: Number(e.target.value) })
              }
              style={{ width: "100%" }}
            />
          </div>

          <div>
            <div style={{ display: "flex", justifyContent: "space-between", fontSize: 12 }}>
              <span>Gatilho de Score de Impacto</span>
              <span className="mono">{cfg.impact_threshold.toFixed(0)}</span>
            </div>
            <input
              type="range"
              min={8}
              max={50}
              step={1}
              value={cfg.impact_threshold}
              onChange={(e) =>
                onUpdateConfig({ ...cfg, impact_threshold: Number(e.target.value) })
              }
              style={{ width: "100%" }}
            />
          </div>

          <div>
            <div style={{ display: "flex", justifyContent: "space-between", fontSize: 12 }}>
              <span>Limite Global de RAM para Smart Trim</span>
              <span className="mono">{cfg.ram_trim_threshold_pct.toFixed(0)}%</span>
            </div>
            <input
              type="range"
              min={60}
              max={95}
              step={1}
              value={cfg.ram_trim_threshold_pct}
              onChange={(e) =>
                onUpdateConfig({ ...cfg, ram_trim_threshold_pct: Number(e.target.value) })
              }
              style={{ width: "100%" }}
            />
          </div>
        </div>
      </div>

      <div className="grid-2">
        <div className="card" style={{ display: "flex", flexDirection: "column", gap: 10 }}>
          <div style={{ display: "flex", alignItems: "center", gap: 6, fontWeight: 700, fontSize: 14 }}>
            <Shield size={15} color="#38bdf8" />
            Whitelist do Jogador (Intocáveis)
          </div>
          <div style={{ fontSize: 11, color: "var(--text-dim)" }}>
            Sistema, Anti-Cheats (Vanguard, EAC, BattlEye) e Drivers já são protegidos por padrão.
          </div>
          <div style={{ display: "flex", gap: 8 }}>
            <input
              className="input"
              style={{ flex: 1 }}
              placeholder="ex: spotify.exe"
              value={newWl}
              onChange={(e) => setNewWl(e.target.value)}
              onKeyDown={(e) => e.key === "Enter" && submitWl()}
            />
            <button className="btn btn-emerald" onClick={submitWl}>
              <Plus size={13} /> Adicionar
            </button>
          </div>
          <div className="chips">
            {cfg.user_whitelist.map((w) => (
              <span key={w} className="chip mono">
                {w}
                <button onClick={() => onUpdateWhitelist(w, false)} title="Remover">
                  <X size={12} />
                </button>
              </span>
            ))}
          </div>
        </div>

        <div className="card" style={{ display: "flex", flexDirection: "column", gap: 10 }}>
          <div style={{ fontWeight: 700, fontSize: 14 }}>Jogos Adicionados Manualmente</div>
          <div style={{ fontSize: 11, color: "var(--text-dim)" }}>
            Jogos da Steam, Epic, Riot e tela cheia D3D são detectados automaticamente. Adicione extras aqui.
          </div>
          <div style={{ display: "flex", gap: 8 }}>
            <input
              className="input"
              style={{ flex: 1 }}
              placeholder="ex: javaw.exe"
              value={newGame}
              onChange={(e) => setNewGame(e.target.value)}
              onKeyDown={(e) => e.key === "Enter" && submitGame()}
            />
            <button className="btn btn-emerald" onClick={submitGame}>
              <Plus size={13} /> Adicionar
            </button>
          </div>
          <div className="chips">
            {cfg.custom_games.length === 0 && (
              <span style={{ fontSize: 11, color: "var(--text-dim)" }}>
                Nenhum jogo customizado adicionado.
              </span>
            )}
            {cfg.custom_games.map((g) => (
              <span key={g} className="chip mono">
                {g}
                <button onClick={() => onRemoveGame(g)} title="Remover">
                  <X size={12} />
                </button>
              </span>
            ))}
          </div>
        </div>
      </div>

      <div
        className="card"
        style={{
          display: "flex",
          justifyContent: "space-between",
          alignItems: "center",
          gap: 12,
          flexWrap: "wrap",
        }}
      >
        <div>
          <div style={{ fontWeight: 700, fontSize: 14 }}>
            Backup &amp; Rollback de Segurança (`snapshot.json`)
          </div>
          <div className="mono" style={{ fontSize: 11, color: "var(--text-dim)", marginTop: 2 }}>
            {data.snapshot_path}
          </div>
          <div style={{ fontSize: 11, color: "var(--text-muted)", marginTop: 4 }}>
            Processos no snapshot: {Object.keys(data.snapshot_state.throttled_processes).length} •
            Plano energia backup: {data.snapshot_state.original_power_plan_guid ? "Sim" : "Não"} •
            Serviços pausados: {data.snapshot_state.paused_services.length} •
            Preferências GPU backup:{" "}
            {Object.keys(data.snapshot_state.original_gpu_preferences ?? {}).length}
          </div>
        </div>

        <button className="btn btn-rose" onClick={onFullRollback}>
          <RotateCcw size={14} /> Restaurar Padrões do Windows Agora
        </button>
      </div>
    </div>
  );
}
