import { useState } from "react";
import { Cpu, Gauge, HardDrive, MemoryStick, ShieldCheck, ShieldAlert, Wifi } from "lucide-react";
import type { DashboardSnapshot, ProcessMetric } from "../types";

interface Props {
  data: DashboardSnapshot;
  onContain: (pid: number) => void;
  onRestore: (pid: number) => void;
  onWhitelist: (exeName: string) => void;
}

export function LiveDashboardTab({ data, onContain, onRestore, onWhitelist }: Props) {
  const [filter, setFilter] = useState("");
  const [hideProtected, setHideProtected] = useState(false);

  const visibleProcesses = data.processes.filter((p) => {
    if (hideProtected && p.containment === "protected") return false;
    if (!filter.trim()) return true;
    return p.exe_name.toLowerCase().includes(filter.trim().toLowerCase());
  });

  const renderBadge = (p: ProcessMetric) => {
    switch (p.containment) {
      case "protected":
        return (
          <span className="badge badge-protected" title={p.containment_detail ?? ""}>
            <ShieldCheck size={12} /> Protegido
          </span>
        );
      case "contained":
        return (
          <span className="badge badge-contained" title={p.containment_detail ?? ""}>
            <ShieldAlert size={12} /> Contido (EcoQoS)
          </span>
        );
      case "ram_trimmed":
        return (
          <span className="badge badge-trimmed" title={p.containment_detail ?? ""}>
            RAM Enxugada
          </span>
        );
      default:
        return <span className="badge badge-normal">Normal</span>;
    }
  };

  return (
    <>
      <div className="kpi-grid">
        <div className="card">
          <div className="kpi-label">
            <span>CPU Sistema</span>
            <Cpu size={14} />
          </div>
          <div className="kpi-value">{data.cpu_total_pct.toFixed(1)}%</div>
          <div className="kpi-sub">{data.topology.summary}</div>
        </div>

        <div className="card">
          <div className="kpi-label">
            <span>Memória RAM</span>
            <MemoryStick size={14} />
          </div>
          <div className="kpi-value">{data.ram_used_pct.toFixed(1)}%</div>
          <div className="kpi-sub">
            {data.ram_used_gb.toFixed(1)} / {data.ram_total_gb.toFixed(1)} GB em uso
          </div>
        </div>

        <div className="card">
          <div className="kpi-label">
            <span>Ping &amp; Jitter</span>
            <Wifi size={14} />
          </div>
          <div className="kpi-value">
            {data.network.current_ping_ms !== null
              ? `${data.network.current_ping_ms.toFixed(1)} ms`
              : "-- ms"}
          </div>
          <div className="kpi-sub">
            Jitter: ±{data.network.jitter_ms.toFixed(1)} ms • Perda: {data.network.packet_loss_pct.toFixed(0)}%
          </div>
        </div>

        <div className="card">
          <div className="kpi-label">
            <span>Processos Contidos</span>
            <Gauge size={14} />
          </div>
          <div className="kpi-value">{data.contained_count}</div>
          <div className="kpi-sub">
            {data.active_game
              ? `Alvo: ${data.active_game.exe_name}`
              : "Aguardando abertura de jogo"}
          </div>
        </div>
      </div>

      <div className="card">
        <div
          style={{
            display: "flex",
            justifyContent: "space-between",
            alignItems: "center",
            gap: 12,
            marginBottom: 12,
            flexWrap: "wrap",
          }}
        >
          <div>
            <div style={{ fontWeight: 700, fontSize: 14 }}>
              Impacto dos Processos em Segundo Plano
            </div>
            <div style={{ color: "var(--text-dim)", fontSize: 11, marginTop: 2 }}>
              O jogo ativo nunca é modificado. Processos pesados acima do limite vão para E-Cores + EcoQoS.
            </div>
          </div>

          <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
            <label
              style={{
                display: "inline-flex",
                alignItems: "center",
                gap: 6,
                fontSize: 12,
                color: "var(--text-muted)",
                cursor: "pointer",
              }}
            >
              <input
                type="checkbox"
                checked={hideProtected}
                onChange={(e) => setHideProtected(e.target.checked)}
              />
              Ocultar protegidos
            </label>
            <input
              className="input"
              placeholder="Filtrar processo (ex: chrome)..."
              value={filter}
              onChange={(e) => setFilter(e.target.value)}
              style={{ width: 210 }}
            />
          </div>
        </div>

        <div className="table-wrap">
          <table>
            <thead>
              <tr>
                <th>Processo</th>
                <th>CPU %</th>
                <th>RAM</th>
                <th>Disco</th>
                <th>Sockets</th>
                <th>Impacto</th>
                <th>Estado</th>
                <th style={{ textAlign: "right" }}>Ações</th>
              </tr>
            </thead>
            <tbody>
              {visibleProcesses.map((p) => (
                <tr key={p.pid}>
                  <td>
                    <div style={{ fontWeight: 600 }}>{p.exe_name}</div>
                    <div className="mono" style={{ fontSize: 10, color: "var(--text-dim)" }}>
                      PID {p.pid}
                    </div>
                  </td>
                  <td className="mono">{p.cpu_pct.toFixed(1)}%</td>
                  <td className="mono">{p.memory_mb.toFixed(0)} MB</td>
                  <td className="mono">
                    <span style={{ display: "inline-flex", alignItems: "center", gap: 4 }}>
                      <HardDrive size={11} color="#64748b" />
                      {p.disk_kbps.toFixed(0)} KB/s
                    </span>
                  </td>
                  <td className="mono">{p.net_endpoints}</td>
                  <td>
                    <span
                      className="mono"
                      style={{
                        fontWeight: 700,
                        color:
                          p.impact_score >= 25
                            ? "#fb7185"
                            : p.impact_score >= 12
                            ? "#fbbf24"
                            : "#94a3b8",
                      }}
                    >
                      {p.impact_score.toFixed(1)}
                    </span>
                  </td>
                  <td>{renderBadge(p)}</td>
                  <td style={{ textAlign: "right" }}>
                    <div style={{ display: "inline-flex", gap: 6 }}>
                      {p.containment === "contained" ? (
                        <button className="btn btn-sm" onClick={() => onRestore(p.pid)}>
                          Restaurar
                        </button>
                      ) : p.containment !== "protected" ? (
                        <button
                          className="btn btn-sm btn-amber"
                          onClick={() => onContain(p.pid)}
                        >
                          Conter
                        </button>
                      ) : null}
                      {p.containment !== "protected" && (
                        <button
                          className="btn btn-sm"
                          onClick={() => onWhitelist(p.exe_name)}
                          title="Adicionar à Whitelist para nunca conter"
                        >
                          + Whitelist
                        </button>
                      )}
                    </div>
                  </td>
                </tr>
              ))}
              {visibleProcesses.length === 0 && (
                <tr>
                  <td colSpan={8} style={{ textAlign: "center", color: "var(--text-dim)", padding: 24 }}>
                    Nenhum processo encontrado para o filtro atual.
                  </td>
                </tr>
              )}
            </tbody>
          </table>
        </div>
      </div>
    </>
  );
}
