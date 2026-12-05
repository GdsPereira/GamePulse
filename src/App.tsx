import { useCallback, useEffect, useState } from "react";
import {
  Activity,
  History,
  Play,
  Shield,
  ShieldAlert,
  ShieldCheck,
  Sliders,
  Square,
  Wifi,
} from "lucide-react";
import { api } from "./api";
import { LiveDashboardTab } from "./components/LiveDashboardTab";
import { NetworkTab } from "./components/NetworkTab";
import { PostMatchTab } from "./components/PostMatchTab";
import { RulesSafetyTab } from "./components/RulesSafetyTab";
import type { AppConfig, DashboardSnapshot, SessionReport } from "./types";

type TabKey = "live" | "post" | "network" | "rules";

export function App() {
  const [tab, setTab] = useState<TabKey>("live");
  const [snapshot, setSnapshot] = useState<DashboardSnapshot | null>(null);
  const [history, setHistory] = useState<SessionReport[]>([]);
  const [feedback, setFeedback] = useState<{ text: string; isError: boolean } | null>(null);

  const refresh = useCallback(async () => {
    try {
      const snap = await api.getDashboardSnapshot();
      setSnapshot(snap);
    } catch (err) {
      setFeedback({ text: String(err), isError: true });
    }
  }, []);

  const refreshHistory = useCallback(async () => {
    try {
      const list = await api.getSessionHistory();
      setHistory(list);
    } catch {
      // ignore initial read error
    }
  }, []);

  useEffect(() => {
    refresh();
    refreshHistory();
    const timer = setInterval(() => {
      refresh();
    }, 2000);
    return () => clearInterval(timer);
  }, [refresh, refreshHistory]);

  const showNotice = (text: string, isError = false) => {
    setFeedback({ text, isError });
  };

  const handleToggleManual = async () => {
    if (!snapshot) return;
    try {
      const next = await api.toggleManualGameMode(
        snapshot.mode !== "gaming",
        "Modo Jogo Manual"
      );
      setSnapshot(next);
      refreshHistory();
    } catch (err) {
      showNotice(String(err), true);
    }
  };

  const handleContain = async (pid: number) => {
    try {
      const msg = await api.containProcessNow(pid);
      showNotice(msg);
      refresh();
    } catch (err) {
      showNotice(String(err), true);
    }
  };

  const handleRestore = async (pid: number) => {
    try {
      const msg = await api.restoreProcessNow(pid);
      showNotice(msg);
      refresh();
    } catch (err) {
      showNotice(String(err), true);
    }
  };

  const handleWhitelist = async (exeName: string, add = true) => {
    try {
      await api.updateWhitelist(exeName, add);
      showNotice(
        add
          ? `'${exeName}' adicionado à Whitelist.`
          : `'${exeName}' removido da Whitelist.`
      );
      refresh();
    } catch (err) {
      showNotice(String(err), true);
    }
  };

  const handleUpdateConfig = async (cfg: AppConfig) => {
    try {
      await api.updateConfig(cfg);
      refresh();
    } catch (err) {
      showNotice(String(err), true);
    }
  };

  const handleToggleNetFeature = async (feature: string, enabled: boolean) => {
    try {
      const msg = await api.setNetworkFeature(feature, enabled);
      showNotice(msg);
      refresh();
    } catch (err) {
      showNotice(String(err), true);
      refresh();
    }
  };

  const handleApplyDns = async (primary: string, secondary: string) => {
    try {
      const msg = await api.applyDns(primary, secondary);
      showNotice(msg);
      refresh();
    } catch (err) {
      showNotice(String(err), true);
    }
  };

  const handleResetDns = async () => {
    try {
      const msg = await api.resetDns();
      showNotice(msg);
      refresh();
    } catch (err) {
      showNotice(String(err), true);
    }
  };

  const handleSetGpuPreference = async (exePath: string, preference: 1 | 2) => {
    try {
      const msg = await api.setGpuPreference(exePath, preference);
      showNotice(msg);
      refresh();
    } catch (err) {
      showNotice(String(err), true);
    }
  };

  const handleFullRollback = async () => {
    try {
      const next = await api.triggerFullRollback();
      setSnapshot(next);
      refreshHistory();
      showNotice("Rollback completo executado. Padrões do Windows restaurados.");
    } catch (err) {
      showNotice(String(err), true);
    }
  };

  return (
    <div className="app-shell">
      <header className="topbar">
        <div className="brand-group">
          <div className="brand-logo">
            <Activity size={18} />
          </div>
          <div>
            <div className="brand-title">GAMEPULSE</div>
            <div className="brand-sub">Otimizador em Segundo Plano • Zero Intervenção no Jogo</div>
          </div>
        </div>

        <div className="topbar-actions">
          {snapshot && (
            <>
              <span
                className={`status-pill ${
                  snapshot.mode === "gaming" ? "gaming" : "idle"
                }`}
              >
                <span className="pulse-dot" />
                {snapshot.mode === "gaming"
                  ? `JOGANDO: ${snapshot.active_game?.exe_name ?? "Ativo"}`
                  : "EM ESPERA"}
              </span>

              <button
                className={`btn ${
                  snapshot.mode === "gaming" ? "btn-rose" : "btn-emerald"
                }`}
                onClick={handleToggleManual}
              >
                {snapshot.mode === "gaming" ? (
                  <>
                    <Square size={12} /> Encerrar Modo Jogo
                  </>
                ) : (
                  <>
                    <Play size={12} /> Modo Jogo (Teste/Forçar)
                  </>
                )}
              </button>

              {snapshot.is_elevated ? (
                <span className="badge badge-trimmed">
                  <ShieldCheck size={12} /> Admin Completo
                </span>
              ) : (
                <button
                  className="btn btn-amber"
                  onClick={() => api.elevateToAdmin().catch((e) => showNotice(String(e), true))}
                  title="Reiniciar como Administrador para liberar QoS DSCP, pausa de Updates e DNS"
                >
                  <ShieldAlert size={13} /> Elevar Admin
                </button>
              )}
            </>
          )}
        </div>
      </header>

      <nav className="nav-tabs">
        <button
          className={`nav-tab ${tab === "live" ? "active" : ""}`}
          onClick={() => setTab("live")}
        >
          <Activity size={14} /> Ao Vivo
        </button>
        <button
          className={`nav-tab ${tab === "post" ? "active" : ""}`}
          onClick={() => {
            setTab("post");
            refreshHistory();
          }}
        >
          <History size={14} /> Pós-Partida
        </button>
        <button
          className={`nav-tab ${tab === "network" ? "active" : ""}`}
          onClick={() => setTab("network")}
        >
          <Wifi size={14} /> Rede &amp; Ping
        </button>
        <button
          className={`nav-tab ${tab === "rules" ? "active" : ""}`}
          onClick={() => setTab("rules")}
        >
          <Sliders size={14} /> Regras &amp; Segurança
        </button>
      </nav>

      <main className="main-content">
        {feedback && (
          <div className={`banner ${feedback.isError ? "error" : ""}`}>
            <span>{feedback.text}</span>
            <button className="btn btn-sm" onClick={() => setFeedback(null)}>
              Fechar
            </button>
          </div>
        )}

        {!snapshot ? (
          <div className="card" style={{ textAlign: "center", padding: 40, color: "var(--text-dim)" }}>
            Inicializando telemetria nativa em Rust...
          </div>
        ) : (
          <>
            {tab === "live" && (
              <LiveDashboardTab
                data={snapshot}
                onContain={handleContain}
                onRestore={handleRestore}
                onWhitelist={(exe) => handleWhitelist(exe, true)}
                onSetGpuPreference={handleSetGpuPreference}
              />
            )}
            {tab === "post" && (
              <PostMatchTab
                history={history}
                onWhitelist={(exe) => handleWhitelist(exe, true)}
                onClearHistory={() =>
                  api.clearSessionHistory().then(() => refreshHistory())
                }
              />
            )}
            {tab === "network" && (
              <NetworkTab
                data={snapshot}
                onToggleFeature={handleToggleNetFeature}
                onRunBenchmark={api.runDnsBenchmark}
                onApplyDns={handleApplyDns}
                onResetDns={handleResetDns}
              />
            )}
            {tab === "rules" && (
              <RulesSafetyTab
                data={snapshot}
                onUpdateConfig={handleUpdateConfig}
                onUpdateWhitelist={handleWhitelist}
                onAddGame={(exe) =>
                  api.addCustomGame(exe).then(() => refresh()).catch((e) => showNotice(String(e), true))
                }
                onRemoveGame={(exe) =>
                  api.removeCustomGame(exe).then(() => refresh()).catch((e) => showNotice(String(e), true))
                }
                onFullRollback={handleFullRollback}
              />
            )}
          </>
        )}
      </main>

      <footer className="footer-hint">
        <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
          <Shield size={12} color="#10b981" />
          Dica: fechar esta janela mantém o GamePulse na bandeja usando ~5 MB de RAM (WebView2 descarregado).
        </span>
        <span className="mono">{snapshot?.last_status_message ?? "Pronto"}</span>
      </footer>
    </div>
  );
}
