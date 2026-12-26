import {
  BatteryCharging,
  BatteryFull,
  BatteryLow,
  Cpu,
  MemoryStick,
  Volume2,
  VolumeX,
} from "lucide-react";
import { SystemStats } from "../types";

interface SystemViewProps {
  stats: SystemStats;
  onVolumeChange: (val: number) => void;
}

export function SystemView({ stats, onVolumeChange }: SystemViewProps) {
  const bat = stats.batteryPercent;
  const batColor = stats.isCharging
    ? "text-[#30D158]"
    : bat !== null && bat <= 20
      ? "text-[#FF453A]"
      : "text-white";

  return (
    <div className="flex flex-col justify-between h-[126px] pt-1">
      {/* Top 3 Metric Pills */}
      <div className="grid grid-cols-3 gap-2">
        {/* Battery */}
        <div className="rounded-2xl bg-white/[0.06] border border-white/[0.07] px-2.5 py-2 flex flex-col justify-between">
          <div className="flex items-center justify-between">
            <span className="text-[10px] font-medium text-white/50">Battery</span>
            {stats.isCharging ? (
              <BatteryCharging className="w-3.5 h-3.5 text-[#30D158]" />
            ) : bat !== null && bat <= 20 ? (
              <BatteryLow className="w-3.5 h-3.5 text-[#FF453A]" />
            ) : (
              <BatteryFull className="w-3.5 h-3.5 text-white/75" />
            )}
          </div>
          <div className="mt-1">
            <span className={`text-[17px] font-semibold tabular-nums ${batColor}`}>
              {bat !== null ? `${bat}%` : "AC"}
            </span>
            <p className="text-[9.5px] text-white/45 leading-tight mt-0.5 truncate">
              {stats.isCharging
                ? "Charging"
                : stats.onAcPower
                  ? "Power Adapter"
                  : "On Battery"}
            </p>
          </div>
        </div>

        {/* CPU */}
        <div className="rounded-2xl bg-white/[0.06] border border-white/[0.07] px-2.5 py-2 flex flex-col justify-between">
          <div className="flex items-center justify-between">
            <span className="text-[10px] font-medium text-white/50">CPU</span>
            <Cpu className="w-3.5 h-3.5 text-[#64D2FF]" />
          </div>
          <div className="mt-1">
            <span className="text-[17px] font-semibold text-white tabular-nums">
              {Math.round(stats.cpuPercent)}%
            </span>
            <div className="w-full h-1 rounded-full bg-white/10 mt-1.5 overflow-hidden">
              <div
                className="h-full rounded-full bg-[#64D2FF] transition-all duration-500"
                style={{ width: `${Math.min(100, stats.cpuPercent)}%` }}
              />
            </div>
          </div>
        </div>

        {/* RAM */}
        <div className="rounded-2xl bg-white/[0.06] border border-white/[0.07] px-2.5 py-2 flex flex-col justify-between">
          <div className="flex items-center justify-between">
            <span className="text-[10px] font-medium text-white/50">Memory</span>
            <MemoryStick className="w-3.5 h-3.5 text-[#BF5AF2]" />
          </div>
          <div className="mt-1">
            <span className="text-[17px] font-semibold text-white tabular-nums">
              {Math.round(stats.ramPercent)}%
            </span>
            <p className="text-[9.5px] text-white/45 leading-tight mt-0.5 tabular-nums">
              {stats.ramUsedGb.toFixed(1)}/{stats.ramTotalGb.toFixed(0)} GB
            </p>
          </div>
        </div>
      </div>

      {/* Interactive Volume Control */}
      <div className="flex items-center gap-2.5 px-2.5 py-2 rounded-2xl bg-white/[0.06] border border-white/[0.07]">
        {stats.isMuted || stats.volumePercent === 0 ? (
          <VolumeX className="w-4 h-4 text-white/50 shrink-0" />
        ) : (
          <Volume2 className="w-4 h-4 text-white/85 shrink-0" />
        )}
        <input
          type="range"
          min={0}
          max={100}
          value={stats.volumePercent}
          onChange={(e) => onVolumeChange(Number(e.target.value))}
          className="apple-slider flex-1"
          style={{
            background: `linear-gradient(to right, #ffffff ${stats.volumePercent}%, rgba(255,255,255,0.16) ${stats.volumePercent}%)`,
            borderRadius: "9999px",
            height: "6px",
          }}
        />
        <span className="text-[11px] font-medium text-white/75 tabular-nums w-8 text-right">
          {stats.volumePercent}%
        </span>
      </div>
    </div>
  );
}
