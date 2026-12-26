import { Pause, Play, RotateCcw, Timer as TimerIcon } from "lucide-react";

interface TimerViewProps {
  mode: "timer" | "stopwatch";
  onModeChange: (mode: "timer" | "stopwatch") => void;
  timerRemainingSec: number;
  timerTotalSec: number;
  timerRunning: boolean;
  onStartPauseTimer: () => void;
  onResetTimer: () => void;
  onSetPreset: (minutes: number) => void;
  stopwatchMs: number;
  stopwatchRunning: boolean;
  onStartPauseStopwatch: () => void;
  onResetStopwatch: () => void;
}

export function formatTimer(sec: number): string {
  const s = Math.max(0, Math.ceil(sec));
  const hrs = Math.floor(s / 3600);
  const mins = Math.floor((s % 3600) / 60);
  const secs = s % 60;
  if (hrs > 0) {
    return `${hrs}:${mins.toString().padStart(2, "0")}:${secs
      .toString()
      .padStart(2, "0")}`;
  }
  return `${mins.toString().padStart(2, "0")}:${secs
    .toString()
    .padStart(2, "0")}`;
}

export function formatStopwatch(ms: number): string {
  const totalSec = Math.floor(ms / 1000);
  const mins = Math.floor(totalSec / 60);
  const secs = totalSec % 60;
  const tenths = Math.floor((ms % 1000) / 100);
  return `${mins.toString().padStart(2, "0")}:${secs
    .toString()
    .padStart(2, "0")}.${tenths}`;
}

const PRESETS = [1, 5, 10, 25];

export function TimerView({
  mode,
  onModeChange,
  timerRemainingSec,
  timerTotalSec,
  timerRunning,
  onStartPauseTimer,
  onResetTimer,
  onSetPreset,
  stopwatchMs,
  stopwatchRunning,
  onStartPauseStopwatch,
  onResetStopwatch,
}: TimerViewProps) {
  const isTimer = mode === "timer";
  const running = isTimer ? timerRunning : stopwatchRunning;
  const progress =
    timerTotalSec > 0 ? Math.max(0, timerRemainingSec / timerTotalSec) : 0;

  return (
    <div className="flex flex-col justify-between h-[126px] pt-0.5">
      {/* Mode Switcher + Presets */}
      <div className="flex items-center justify-between gap-2">
        <div className="flex bg-white/[0.08] p-0.5 rounded-full">
          <button
            type="button"
            onClick={() => onModeChange("timer")}
            className={`px-2.5 py-0.5 rounded-full text-[11px] font-medium transition-all ${
              isTimer
                ? "bg-[#FF9F0A] text-black shadow-sm"
                : "text-white/65 hover:text-white"
            }`}
          >
            Timer
          </button>
          <button
            type="button"
            onClick={() => onModeChange("stopwatch")}
            className={`px-2.5 py-0.5 rounded-full text-[11px] font-medium transition-all ${
              !isTimer
                ? "bg-[#FF9F0A] text-black shadow-sm"
                : "text-white/65 hover:text-white"
            }`}
          >
            Stopwatch
          </button>
        </div>

        {isTimer && (
          <div className="flex items-center gap-1">
            {PRESETS.map((m) => (
              <button
                key={m}
                type="button"
                onClick={() => onSetPreset(m)}
                className="px-2 py-0.5 rounded-full text-[10px] font-medium bg-white/[0.08] hover:bg-white/[0.16] text-white/80 transition-colors"
              >
                {m}m
              </button>
            ))}
          </div>
        )}
      </div>

      {/* Main Apple-style Amber Readout + Circular Controls */}
      <div className="flex items-center justify-between px-1 py-1">
        <div className="flex items-center gap-2.5">
          <button
            type="button"
            onClick={isTimer ? onStartPauseTimer : onStartPauseStopwatch}
            className={`w-10 h-10 rounded-full flex items-center justify-center transition-all active:scale-90 ${
              running
                ? "bg-[#FF9F0A]/25 text-[#FF9F0A] ring-1 ring-[#FF9F0A]/40"
                : "bg-[#30D158]/25 text-[#30D158] ring-1 ring-[#30D158]/40"
            }`}
            aria-label={running ? "Pause" : "Start"}
          >
            {running ? (
              <Pause className="w-4 h-4 fill-current" />
            ) : (
              <Play className="w-4 h-4 fill-current ml-0.5" />
            )}
          </button>

          <button
            type="button"
            onClick={isTimer ? onResetTimer : onResetStopwatch}
            className="w-10 h-10 rounded-full bg-white/[0.1] hover:bg-white/[0.16] text-white/80 flex items-center justify-center transition-all active:scale-90"
            aria-label="Reset"
          >
            <RotateCcw className="w-4 h-4" />
          </button>
        </div>

        <div className="flex flex-col items-end">
          <div className="flex items-center gap-1.5 text-[#FF9F0A]">
            <TimerIcon className="w-3.5 h-3.5 opacity-80" />
            <span className="text-[11px] font-medium uppercase tracking-wider opacity-80">
              {isTimer ? "Countdown" : "Elapsed"}
            </span>
          </div>
          <span className="text-[32px] font-light tracking-tight text-[#FF9F0A] tabular-nums leading-none mt-1">
            {isTimer
              ? formatTimer(timerRemainingSec)
              : formatStopwatch(stopwatchMs)}
          </span>
        </div>
      </div>

      {/* Subtle Progress Bar for Timer */}
      <div className="h-[3px] w-full rounded-full bg-white/10 overflow-hidden">
        <div
          className="h-full rounded-full bg-[#FF9F0A] transition-all duration-300"
          style={{ width: isTimer ? `${progress * 100}%` : running ? "100%" : "0%" }}
        />
      </div>
    </div>
  );
}
