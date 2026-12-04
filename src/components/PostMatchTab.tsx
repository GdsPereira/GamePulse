import { Clock, ShieldCheck, Trash2, Trophy } from "lucide-react";
import type { SessionReport } from "../types";

interface Props {
  history: SessionReport[];
  onWhitelist: (exeName: string) => void;
  onClearHistory: () => void;
}

function formatDuration(secs: number): string {
  const m = Math.floor(secs / 60);
  const s = secs % 60;
  return `${m}m ${s}s`;
}

export function PostMatchTab({ history, onWhitelist, onClearHistory }: Props) {
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 12 }}>
      <div
        className="card"
        style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}
      >
        <div>
          <div style={{ fontWeight: 700, fontSize: 14 }}>Relatórios Pós-Partida</div>
          <div style={{ fontSize: 11, color: "var(--text-dim)" }}>
            Resumo automático gerado ao fechar um jogo (ou ao encerrar o Modo Jogo Manual).
          </div>
        </div>
        {history.length > 0 && (
          <button className="btn btn-sm btn-rose" onClick={onClearHistory}>
            <Trash2 size={13} /> Limpar Histórico
          </button>
        )}
      </div>

      {history.length === 0 && (
        <div className="card" style={{ textAlign: "center", padding: 36, color: "var(--text-dim)" }}>
          <Trophy size={28} style={{ marginBottom: 8, opacity: 0.5 }} />
          <div>Nenhuma sessão registrada ainda.</div>
          <div style={{ fontSize: 11, marginTop: 4 }}>
            Abra um jogo ou use &quot;Modo Jogo (Teste/Forçar)&quot; no topo para gerar seu primeiro diagnóstico.
          </div>
        </div>
      )}

      {history.map((sess) => (
        <div key={sess.id} className="card">
          <div
            style={{
              display: "flex",
              justifyContent: "space-between",
              alignItems: "center",
              flexWrap: "wrap",
              gap: 10,
              marginBottom: 12,
            }}
          >
            <div>
              <div style={{ fontWeight: 700, fontSize: 15, color: "#34d399" }}>
                {sess.game_name}
              </div>
              <div style={{ fontSize: 11, color: "var(--text-dim)", display: "flex", gap: 12, marginTop: 3 }}>
                <span style={{ display: "inline-flex", alignItems: "center", gap: 4 }}>
                  <Clock size={11} /> Duração: {formatDuration(sess.duration_secs)}
                </span>
                <span>RAM Pico: {sess.peak_ram_pct.toFixed(1)}%</span>
                <span>
                  Ping Médio:{" "}
                  {sess.avg_ping_ms !== null ? `${sess.avg_ping_ms.toFixed(1)} ms` : "--"} (±
                  {sess.avg_jitter_ms.toFixed(1)} ms)
                </span>
                <span>Contenções: {sess.total_contained_actions}</span>
              </div>
            </div>
          </div>

          {sess.top_villains.length === 0 ? (
            <div style={{ color: "var(--text-dim)", fontSize: 12 }}>
              Nenhum vilão relevante interferiu durante esta sessão.
            </div>
          ) : (
            <div className="table-wrap">
              <table>
                <thead>
                  <tr>
                    <th>Vilão da Partida</th>
                    <th>CPU Pico</th>
                    <th>RAM Pico</th>
                    <th>Disco Pico</th>
                    <th>Impacto Máx</th>
                    <th>Status</th>
                    <th style={{ textAlign: "right" }}>Regra</th>
                  </tr>
                </thead>
                <tbody>
                  {sess.top_villains.map((v) => (
                    <tr key={v.exe_name}>
                      <td style={{ fontWeight: 600 }}>{v.exe_name}</td>
                      <td className="mono">{v.peak_cpu_pct.toFixed(1)}%</td>
                      <td className="mono">{v.peak_memory_mb.toFixed(0)} MB</td>
                      <td className="mono">{v.peak_disk_kbps.toFixed(0)} KB/s</td>
                      <td className="mono" style={{ fontWeight: 700, color: "#fbbf24" }}>
                        {v.max_impact_score.toFixed(1)}
                      </td>
                      <td>
                        {v.was_contained ? (
                          <span className="badge badge-contained">Contido</span>
                        ) : (
                          <span className="badge badge-normal">Monitorado</span>
                        )}
                      </td>
                      <td style={{ textAlign: "right" }}>
                        <button
                          className="btn btn-sm"
                          onClick={() => onWhitelist(v.exe_name)}
                        >
                          <ShieldCheck size={12} /> Whitelist
                        </button>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </div>
      ))}
    </div>
  );
}
