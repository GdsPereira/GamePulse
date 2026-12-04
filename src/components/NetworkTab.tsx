import { useState } from "react";
import { Activity, Globe, Lock, RefreshCw } from "lucide-react";
import type { DashboardSnapshot, DnsBenchmarkResult } from "../types";

interface Props {
  data: DashboardSnapshot;
  onToggleFeature: (feature: string, enabled: boolean) => void;
  onRunBenchmark: () => Promise<DnsBenchmarkResult[]>;
  onApplyDns: (primary: string, secondary: string) => void;
  onResetDns: () => void;
}

export function NetworkTab({
  data,
  onToggleFeature,
  onRunBenchmark,
  onApplyDns,
  onResetDns,
}: Props) {
  const [benchResults, setBenchResults] = useState<DnsBenchmarkResult[]>([]);
  const [benchLoading, setBenchLoading] = useState(false);

  const handleBenchmark = async () => {
    setBenchLoading(true);
    try {
      const res = await onRunBenchmark();
      setBenchResults(res);
    } finally {
      setBenchLoading(false);
    }
  };

  const samples = data.network.samples;
  const validPings = samples.map((s) => s.ping_ms).filter((v): v is number => v !== null);
  const maxPing = Math.max(40, ...validPings);
  const width = 680;
  const height = 110;

  const points = samples
    .map((s, idx) => {
      const x = samples.length > 1 ? (idx / (samples.length - 1)) * width : width / 2;
      const val = s.ping_ms ?? maxPing;
      const y = height - Math.min(1, Math.max(0, val / maxPing)) * (height - 16) - 8;
      return `${x.toFixed(1)},${y.toFixed(1)}`;
    })
    .join(" ");

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 12 }}>
      <div className="card">
        <div
          style={{
            display: "flex",
            justifyContent: "space-between",
            alignItems: "center",
            marginBottom: 10,
          }}
        >
          <div style={{ display: "flex", alignItems: "center", gap: 8, fontWeight: 700, fontSize: 14 }}>
            <Activity size={16} color="#10b981" />
            Telemetria de Latência &amp; Jitter (Tempo Real)
          </div>
          <div className="mono" style={{ fontSize: 12, color: "var(--text-muted)" }}>
            Média:{" "}
            {data.network.avg_ping_ms !== null
              ? `${data.network.avg_ping_ms.toFixed(1)} ms`
              : "--"}{" "}
            • Jitter: ±{data.network.jitter_ms.toFixed(1)} ms • Perda:{" "}
            {data.network.packet_loss_pct.toFixed(0)}%
          </div>
        </div>

        <svg
          viewBox={`0 0 ${width} ${height}`}
          style={{
            width: "100%",
            height: 120,
            background: "var(--bg-subtle)",
            borderRadius: 10,
            border: "1px solid var(--border)",
          }}
        >
          {samples.length > 1 && (
            <polyline
              fill="none"
              stroke="#10b981"
              strokeWidth="2.5"
              strokeLinejoin="round"
              points={points}
            />
          )}
        </svg>
      </div>

      <div className="card" style={{ display: "flex", flexDirection: "column", gap: 8 }}>
        <div
          style={{
            display: "flex",
            justifyContent: "space-between",
            alignItems: "center",
            marginBottom: 4,
          }}
        >
          <div style={{ fontWeight: 700, fontSize: 14 }}>Otimizações Locais de Rede</div>
          {!data.is_elevated && (
            <span className="badge badge-contained">
              <Lock size={11} /> Requer Admin para alterar sistema
            </span>
          )}
        </div>

        <div className="switch-row">
          <div>
            <div style={{ fontWeight: 600 }}>Policy QoS DSCP 46 (Prioridade Máxima ao Jogo)</div>
            <div style={{ fontSize: 11, color: "var(--text-dim)" }}>
              Marca pacotes do executável do jogo como Expedited Forwarding na fila do Windows.
            </div>
          </div>
          <input
            type="checkbox"
            checked={data.config.auto_qos_dscp}
            onChange={(e) => onToggleFeature("qos", e.target.checked)}
          />
        </div>

        <div className="switch-row">
          <div>
            <div style={{ fontWeight: 600 }}>Pausar Windows Update / BITS em Segundo Plano</div>
            <div style={{ fontSize: 11, color: "var(--text-dim)" }}>
              Pausa apenas se estiverem rodando (BITS e DoSvc) e restaura automaticamente ao sair.
            </div>
          </div>
          <input
            type="checkbox"
            checked={data.config.auto_pause_updates}
            onChange={(e) => onToggleFeature("pause_updates", e.target.checked)}
          />
        </div>

        <div className="switch-row">
          <div>
            <div style={{ fontWeight: 600 }}>MMCSS Network Unthrottle</div>
            <div style={{ fontSize: 11, color: "var(--text-dim)" }}>
              Remove limitação de 10 pacotes/ms do agendador multimídia durante áudio/vídeo em jogo.
            </div>
          </div>
          <input
            type="checkbox"
            checked={data.config.auto_mmcss}
            onChange={(e) => onToggleFeature("mmcss", e.target.checked)}
          />
        </div>

        <div className="switch-row">
          <div>
            <div style={{ fontWeight: 600 }}>Anti-Lag Spike Wi-Fi (Pausar Scan de Redes)</div>
            <div style={{ fontSize: 11, color: "var(--text-dim)" }}>
              Opt-in: pausa varreduras periódicas de SSID durante a partida (reversão garantida no rollback).
            </div>
          </div>
          <input
            type="checkbox"
            checked={data.config.wifi_scan_suppression_opt_in}
            onChange={(e) => onToggleFeature("wifi_scan", e.target.checked)}
          />
        </div>
      </div>

      <div className="card">
        <div
          style={{
            display: "flex",
            justifyContent: "space-between",
            alignItems: "center",
            gap: 10,
            marginBottom: 10,
            flexWrap: "wrap",
          }}
        >
          <div>
            <div style={{ display: "flex", alignItems: "center", gap: 7, fontWeight: 700, fontSize: 14 }}>
              <Globe size={15} color="#38bdf8" />
              Testador &amp; Trocador de DNS
            </div>
            <div style={{ fontSize: 11, color: "var(--text-dim)", marginTop: 2 }}>
              DNS Atual:{" "}
              <span className="mono">
                {data.network.active_dns.length > 0
                  ? data.network.active_dns.join(", ")
                  : "DHCP / Automático"}
              </span>
            </div>
          </div>

          <div style={{ display: "flex", gap: 8 }}>
            <button className="btn" onClick={onResetDns}>
              Restaurar DHCP/Padrão
            </button>
            <button
              className="btn btn-emerald"
              onClick={handleBenchmark}
              disabled={benchLoading}
            >
              <RefreshCw size={13} />
              {benchLoading ? "Testando..." : "Testar Latência DNS"}
            </button>
          </div>
        </div>

        {benchResults.length > 0 && (
          <div className="table-wrap">
            <table>
              <thead>
                <tr>
                  <th>Provedor</th>
                  <th>Primário / Secundário</th>
                  <th>Média</th>
                  <th>Mínimo</th>
                  <th>Jitter</th>
                  <th>Perda</th>
                  <th style={{ textAlign: "right" }}>Ação</th>
                </tr>
              </thead>
              <tbody>
                {benchResults.map((r) => (
                  <tr key={r.provider}>
                    <td style={{ fontWeight: 600 }}>{r.provider}</td>
                    <td className="mono">
                      {r.primary} / {r.secondary}
                    </td>
                    <td className="mono">
                      {r.avg_ms !== null ? `${r.avg_ms.toFixed(1)} ms` : "Timeout"}
                    </td>
                    <td className="mono">
                      {r.min_ms !== null ? `${r.min_ms.toFixed(1)} ms` : "--"}
                    </td>
                    <td className="mono">
                      {r.jitter_ms !== null ? `±${r.jitter_ms.toFixed(1)} ms` : "--"}
                    </td>
                    <td className="mono">{r.loss_pct.toFixed(0)}%</td>
                    <td style={{ textAlign: "right" }}>
                      <button
                        className="btn btn-sm btn-emerald"
                        onClick={() => onApplyDns(r.primary, r.secondary)}
                      >
                        Aplicar
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>
    </div>
  );
}
