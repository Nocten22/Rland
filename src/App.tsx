import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { AnimatePresence, motion } from "framer-motion";
import {
  Activity,
  BatteryCharging,
  CheckCircle2,
  Disc3,
  Eye,
  EyeOff,
  FolderUp,
  Inbox,
  Music2,
  Timer as TimerIcon,
  Volume2,
  VolumeX,
} from "lucide-react";
import { MediaView } from "./components/MediaView";
import { ShelfView } from "./components/ShelfView";
import { SystemView } from "./components/SystemView";
import { formatStopwatch, formatTimer, TimerView } from "./components/TimerView";
import { Waveform } from "./components/Waveform";
import { HudAlert, IslandTab, MediaState, ShelfFile, SystemStats } from "./types";

const DEFAULT_MEDIA: MediaState = {
  active: false,
  appName: "",
  title: "",
  artist: "",
  album: "",
  isPlaying: false,
  positionSec: 0,
  durationSec: 0,
  artworkUrl: null,
};

const DEFAULT_STATS: SystemStats = {
  cpuPercent: 0,
  ramPercent: 0,
  ramUsedGb: 0,
  ramTotalGb: 0,
  batteryPercent: null,
  isCharging: false,
  onAcPower: true,
  volumePercent: 50,
  isMuted: false,
  platform: "macos",
};

const SPRING = {
  type: "spring" as const,
  stiffness: 430,
  damping: 33,
  mass: 0.85,
};

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export default function App() {
  const [expanded, setExpanded] = useState(false);
  const [pinned, setPinned] = useState(false);
  const [autoHide, setAutoHide] = useState<boolean>(() => {
    try {
      return localStorage.getItem("rland_autohide") === "true";
    } catch {
      return false;
    }
  });
  const [isAutoHidden, setIsAutoHidden] = useState(false);
  const [activeTab, setActiveTab] = useState<IslandTab>("media");
  const [nowClock, setNowClock] = useState("");

  // Native data states
  const [media, setMedia] = useState<MediaState>(DEFAULT_MEDIA);
  const [stats, setStats] = useState<SystemStats>(DEFAULT_STATS);
  const [shelfFiles, setShelfFiles] = useState<ShelfFile[]>([]);
  const [isDraggingOver, setIsDraggingOver] = useState(false);

  // Timer & Stopwatch state
  const [timerMode, setTimerMode] = useState<"timer" | "stopwatch">("timer");
  const [timerTotalSec, setTimerTotalSec] = useState(300);
  const [timerRemainingSec, setTimerRemainingSec] = useState(300);
  const [timerRunning, setTimerRunning] = useState(false);
  const [stopwatchMs, setStopwatchMs] = useState(0);
  const [stopwatchRunning, setStopwatchRunning] = useState(false);

  // Transient HUD Alert (Charging / Volume / Timer Done / File Added)
  const [hudAlert, setHudAlert] = useState<HudAlert | null>(null);
  const hudTimeoutRef = useRef<number | null>(null);
  const collapseTimerRef = useRef<number | null>(null);
  const autoHideTimerRef = useRef<number | null>(null);
  const prevChargingRef = useRef<boolean | null>(null);
  const prevVolumeRef = useRef<number | null>(null);
  const volChangeSourceRef = useRef<"ui" | "os">("os");
  const pinnedRef = useRef(pinned);
  const isDraggingRef = useRef(isDraggingOver);

  useEffect(() => {
    pinnedRef.current = pinned;
  }, [pinned]);

  useEffect(() => {
    isDraggingRef.current = isDraggingOver;
  }, [isDraggingOver]);

  const showHud = useCallback((alert: HudAlert, durationMs = 2300) => {
    setIsAutoHidden(false);
    setHudAlert(alert);
    if (hudTimeoutRef.current) window.clearTimeout(hudTimeoutRef.current);
    hudTimeoutRef.current = window.setTimeout(() => {
      setHudAlert(null);
    }, durationMs);
  }, []);

  // Persist autoHide setting
  useEffect(() => {
    try {
      localStorage.setItem("rland_autohide", String(autoHide));
    } catch {
      // ignore
    }
    if (!autoHide) {
      setIsAutoHidden(false);
    }
  }, [autoHide]);

  // Auto-hide countdown when idle
  useEffect(() => {
    if (autoHideTimerRef.current) {
      window.clearTimeout(autoHideTimerRef.current);
      autoHideTimerRef.current = null;
    }

    if (autoHide && !expanded && !pinned && !isDraggingOver && !hudAlert) {
      autoHideTimerRef.current = window.setTimeout(() => {
        setIsAutoHidden(true);
      }, 2800);
    } else {
      setIsAutoHidden(false);
    }

    return () => {
      if (autoHideTimerRef.current) {
        window.clearTimeout(autoHideTimerRef.current);
      }
    };
  }, [autoHide, expanded, pinned, isDraggingOver, hudAlert]);

  const hasActiveTimer =
    timerRunning || stopwatchRunning || (timerRemainingSec > 0 && timerRemainingSec < timerTotalSec);
  const hasActiveMedia = media.active;
  const showSplitSatellite =
    !expanded && !hudAlert && !isAutoHidden && hasActiveMedia && hasActiveTimer;

  // Dynamic native OS window sizing so invisible transparent space never blocks clicks underneath
  useEffect(() => {
    if (!isTauriRuntime()) return;

    let targetW = 230;
    let targetH = 54;
    let flushTop = false;

    if (expanded || isDraggingOver) {
      targetW = 438;
      targetH = 212;
    } else if (hudAlert) {
      targetW = 310;
      targetH = 60;
    } else if (isAutoHidden) {
      // Tiny unobtrusive hover hot-zone flush at top-center edge
      targetW = 160;
      targetH = 18;
      flushTop = true;
    } else if (showSplitSatellite) {
      targetW = 294;
      targetH = 54;
    } else if (hasActiveMedia || hasActiveTimer) {
      targetW = 256;
      targetH = 54;
    }

    if (expanded || isDraggingOver || hudAlert) {
      invoke("set_island_frame", { width: targetW, height: targetH, flushTop }).catch(() => {});
    } else {
      const t = window.setTimeout(() => {
        invoke("set_island_frame", { width: targetW, height: targetH, flushTop }).catch(() => {});
      }, 300);
      return () => window.clearTimeout(t);
    }
  }, [
    expanded,
    isDraggingOver,
    hudAlert,
    isAutoHidden,
    showSplitSatellite,
    hasActiveMedia,
    hasActiveTimer,
  ]);

  // Live clock (HH:MM)
  useEffect(() => {
    const updateClock = () => {
      const d = new Date();
      setNowClock(
        d.toLocaleTimeString([], {
          hour: "2-digit",
          minute: "2-digit",
          hour12: false,
        })
      );
    };
    updateClock();
    const id = window.setInterval(updateClock, 10000);
    return () => window.clearInterval(id);
  }, []);

  // Poll native media & system telemetry from Rust backend
  useEffect(() => {
    if (!isTauriRuntime()) return;

    let mounted = true;
    const pollMedia = async () => {
      try {
        const m = await invoke<MediaState>("get_now_playing");
        if (mounted) setMedia(m);
      } catch {
        // ignore transient errors
      }
    };

    const pollSystem = async () => {
      try {
        const s = await invoke<SystemStats>("get_system_stats");
        if (!mounted) return;
        setStats(s);

        // Trigger authentic Apple charging HUD when charger plugs in
        if (prevChargingRef.current !== null && !prevChargingRef.current && s.isCharging) {
          showHud({ type: "charging", percent: s.batteryPercent ?? 100 }, 2600);
        }
        prevChargingRef.current = s.isCharging;

        // Trigger volume HUD when OS volume changes externally
        if (
          prevVolumeRef.current !== null &&
          prevVolumeRef.current !== s.volumePercent &&
          volChangeSourceRef.current === "os"
        ) {
          showHud({ type: "volume", percent: s.volumePercent, muted: s.isMuted }, 1900);
        }
        prevVolumeRef.current = s.volumePercent;
        volChangeSourceRef.current = "os";
      } catch {
        // ignore transient errors
      }
    };

    pollMedia();
    pollSystem();
    const mediaId = window.setInterval(pollMedia, 1800);
    const sysId = window.setInterval(pollSystem, 2500);

    return () => {
      mounted = false;
      window.clearInterval(mediaId);
      window.clearInterval(sysId);
    };
  }, [showHud]);

  // Listen to native OS drag & drop + tray Auto-Hide toggle from Rust
  useEffect(() => {
    if (!isTauriRuntime()) return;

    const unlistenDrag = listen<boolean>("island-drag-state", (event) => {
      const dragging = event.payload;
      setIsDraggingOver(dragging);
      if (dragging) {
        setIsAutoHidden(false);
        setActiveTab("shelf");
        setExpanded(true);
      }
    });

    const unlistenDrop = listen<ShelfFile[]>("island-files-dropped", (event) => {
      const dropped = event.payload;
      if (dropped && dropped.length > 0) {
        setShelfFiles((prev) => {
          const existing = new Set(prev.map((f) => f.path));
          const unique = dropped.filter((f) => !existing.has(f.path));
          return [...unique, ...prev];
        });
        setIsAutoHidden(false);
        setActiveTab("shelf");
        setExpanded(true);
        showHud({ type: "fileAdded", count: dropped.length }, 2000);
      }
    });

    const unlistenAutoHide = listen("island-toggle-autohide", () => {
      setAutoHide((prev) => !prev);
      setIsAutoHidden(false);
    });

    const unlistenHover = listen<boolean>("island-hover", (event) => {
      if (event.payload) {
        if (collapseTimerRef.current) {
          window.clearTimeout(collapseTimerRef.current);
          collapseTimerRef.current = null;
        }
        setIsAutoHidden(false);
        setExpanded(true);
      } else {
        if (pinnedRef.current || isDraggingRef.current) return;
        if (collapseTimerRef.current) {
          window.clearTimeout(collapseTimerRef.current);
        }
        collapseTimerRef.current = window.setTimeout(() => {
          if (!pinnedRef.current && !isDraggingRef.current) {
            setExpanded(false);
          }
        }, 260);
      }
    });

    return () => {
      unlistenDrag.then((f) => f());
      unlistenDrop.then((f) => f());
      unlistenAutoHide.then((f) => f());
      unlistenHover.then((f) => f());
    };
  }, [showHud]);

  // Countdown Timer tick
  useEffect(() => {
    if (!timerRunning) return;
    const id = window.setInterval(() => {
      setTimerRemainingSec((prev) => {
        if (prev <= 1) {
          setTimerRunning(false);
          showHud({ type: "timerDone" }, 3500);
          return 0;
        }
        return prev - 1;
      });
    }, 1000);
    return () => window.clearInterval(id);
  }, [timerRunning, showHud]);

  // Stopwatch tick
  useEffect(() => {
    if (!stopwatchRunning) return;
    const id = window.setInterval(() => {
      setStopwatchMs((prev) => prev + 100);
    }, 100);
    return () => window.clearInterval(id);
  }, [stopwatchRunning]);

  // Hover enter / leave with smooth grace delay
  const handleMouseEnter = () => {
    if (collapseTimerRef.current) {
      window.clearTimeout(collapseTimerRef.current);
      collapseTimerRef.current = null;
    }
    setIsAutoHidden(false);
    setExpanded(true);
  };

  const handleMouseLeave = () => {
    if (pinned || isDraggingOver) return;
    collapseTimerRef.current = window.setTimeout(() => {
      setExpanded(false);
    }, 260);
  };

  const handleMediaControl = async (action: "play_pause" | "next" | "prev") => {
    if (!isTauriRuntime()) return;
    try {
      await invoke("control_media", { action });
      if (action === "play_pause") {
        setMedia((m) => ({ ...m, isPlaying: !m.isPlaying }));
      }
      window.setTimeout(async () => {
        const m = await invoke<MediaState>("get_now_playing");
        setMedia(m);
      }, 350);
    } catch {
      // ignore
    }
  };

  const handleVolumeChange = async (val: number) => {
    volChangeSourceRef.current = "ui";
    setStats((s) => ({ ...s, volumePercent: val, isMuted: val === 0 }));
    if (isTauriRuntime()) {
      invoke("set_system_volume", { percent: val }).catch(() => {});
    }
  };

  const handleOpenFile = (path: string) => {
    if (isTauriRuntime()) invoke("open_shelf_file", { path }).catch(() => {});
  };

  const handleRevealFile = (path: string) => {
    if (isTauriRuntime()) invoke("reveal_shelf_file", { path }).catch(() => {});
  };

  // Compute pill dimensions for Framer Motion spring morph
  const pillWidth =
    expanded || isDraggingOver
      ? 408
      : hudAlert
        ? 268
        : isAutoHidden
          ? 92
          : hasActiveMedia || hasActiveTimer
            ? 226
            : 186;

  const pillHeight =
    expanded || isDraggingOver ? 184 : hudAlert ? 40 : isAutoHidden ? 6 : 36;
  const pillRadius = expanded || isDraggingOver ? 36 : 9999;

  const tabs: { id: IslandTab; label: string; icon: typeof Music2; badge?: number }[] = [
    { id: "media", label: "Music", icon: Music2 },
    { id: "timer", label: "Timer", icon: TimerIcon },
    { id: "system", label: "System", icon: Activity },
    { id: "shelf", label: "Shelf", icon: Inbox, badge: shelfFiles.length },
  ];

  return (
    <div
      className={`w-full h-full flex items-start justify-center pointer-events-none ${
        isAutoHidden ? "pt-0" : "pt-[4px]"
      }`}
    >
      <div
        className={`flex items-center gap-2 pointer-events-auto ${
          isAutoHidden ? "px-6 pb-3" : ""
        }`}
        onMouseEnter={handleMouseEnter}
        onMouseLeave={handleMouseLeave}
      >
        {/* Main Dynamic Island Pill */}
        <motion.div
          layout
          animate={{
            width: pillWidth,
            height: pillHeight,
            borderRadius: pillRadius,
            opacity: isAutoHidden ? 0.55 : 1,
          }}
          transition={SPRING}
          onClick={() => {
            if (!expanded) {
              setIsAutoHidden(false);
              setExpanded(true);
            }
          }}
          className="island-pill relative overflow-hidden text-white cursor-default"
        >
          <AnimatePresence mode="wait">
            {isAutoHidden && !expanded && !hudAlert && !isDraggingOver ? (
              /* ================= AUTO-HIDDEN EDGE BAR ================= */
              <motion.div
                key="autohidden"
                initial={{ opacity: 0 }}
                animate={{ opacity: 1 }}
                exit={{ opacity: 0 }}
                className="w-full h-full flex items-center justify-center"
              >
                <span className="w-10 h-[2px] rounded-full bg-white/30" />
              </motion.div>
            ) : expanded || isDraggingOver ? (
              /* ================= EXPANDED VIEW ================= */
              <motion.div
                key="expanded"
                initial={{ opacity: 0, scale: 0.96, filter: "blur(4px)" }}
                animate={{ opacity: 1, scale: 1, filter: "blur(0px)" }}
                exit={{ opacity: 0, scale: 0.96, filter: "blur(4px)" }}
                transition={{ duration: 0.18 }}
                className="w-full h-full px-4 pt-3 pb-3 flex flex-col justify-between"
              >
                {/* Top Segmented Pill Navigation */}
                <div className="flex items-center justify-between gap-1.5">
                  <div className="flex items-center gap-1 bg-white/[0.06] p-0.5 rounded-full">
                    {tabs.map((t) => {
                      const Icon = t.icon;
                      const isActive = activeTab === t.id;
                      return (
                        <button
                          key={t.id}
                          type="button"
                          onClick={() => setActiveTab(t.id)}
                          className={`relative flex items-center gap-1 px-2.5 py-1 rounded-full text-[11px] font-medium transition-colors ${
                            isActive
                              ? "text-white"
                              : "text-white/50 hover:text-white/80"
                          }`}
                        >
                          {isActive && (
                            <motion.span
                              layoutId="activeTabBg"
                              transition={SPRING}
                              className="absolute inset-0 rounded-full bg-white/[0.15]"
                            />
                          )}
                          <Icon className="w-3 h-3 relative z-10" />
                          <span className="relative z-10">{t.label}</span>
                          {t.badge ? (
                            <span className="relative z-10 ml-0.5 px-1 rounded-full bg-[#0A84FF] text-[9px] font-semibold text-white">
                              {t.badge}
                            </span>
                          ) : null}
                        </button>
                      );
                    })}
                  </div>

                  {/* Right controls: Auto-Hide Toggle + Pin/Clock */}
                  <div className="flex items-center gap-1">
                    <button
                      type="button"
                      onClick={() => setAutoHide((a) => !a)}
                      title={autoHide ? "Auto-Hide: Aktif" : "Auto-Hide: Nonaktif"}
                      className={`p-1 rounded-full transition-colors ${
                        autoHide
                          ? "bg-[#0A84FF]/25 text-[#64D2FF]"
                          : "text-white/35 hover:text-white/75 hover:bg-white/10"
                      }`}
                    >
                      {autoHide ? (
                        <EyeOff className="w-3.5 h-3.5" />
                      ) : (
                        <Eye className="w-3.5 h-3.5" />
                      )}
                    </button>

                    <button
                      type="button"
                      onClick={() => setPinned((p) => !p)}
                      title={pinned ? "Unpin Island" : "Keep Expanded"}
                      className={`px-2 py-0.5 rounded-full text-[10px] font-medium transition-colors ${
                        pinned
                          ? "bg-white/20 text-white"
                          : "text-white/40 hover:text-white/75"
                      }`}
                    >
                      {pinned ? "Pinned" : nowClock}
                    </button>
                  </div>
                </div>

                {/* Active Feature Content */}
                <div className="mt-1.5">
                  {activeTab === "media" && (
                    <MediaView media={media} onControl={handleMediaControl} />
                  )}
                  {activeTab === "timer" && (
                    <TimerView
                      mode={timerMode}
                      onModeChange={setTimerMode}
                      timerRemainingSec={timerRemainingSec}
                      timerTotalSec={timerTotalSec}
                      timerRunning={timerRunning}
                      onStartPauseTimer={() => {
                        if (timerRemainingSec === 0) setTimerRemainingSec(timerTotalSec);
                        setTimerRunning((r) => !r);
                      }}
                      onResetTimer={() => {
                        setTimerRunning(false);
                        setTimerRemainingSec(timerTotalSec);
                      }}
                      onSetPreset={(mins) => {
                        setTimerRunning(false);
                        setTimerTotalSec(mins * 60);
                        setTimerRemainingSec(mins * 60);
                      }}
                      stopwatchMs={stopwatchMs}
                      stopwatchRunning={stopwatchRunning}
                      onStartPauseStopwatch={() => setStopwatchRunning((r) => !r)}
                      onResetStopwatch={() => {
                        setStopwatchRunning(false);
                        setStopwatchMs(0);
                      }}
                    />
                  )}
                  {activeTab === "system" && (
                    <SystemView stats={stats} onVolumeChange={handleVolumeChange} />
                  )}
                  {activeTab === "shelf" && (
                    <ShelfView
                      files={shelfFiles}
                      isDraggingOver={isDraggingOver}
                      onOpen={handleOpenFile}
                      onReveal={handleRevealFile}
                      onRemove={(p) =>
                        setShelfFiles((prev) => prev.filter((f) => f.path !== p))
                      }
                      onClearAll={() => setShelfFiles([])}
                    />
                  )}
                </div>
              </motion.div>
            ) : hudAlert ? (
              /* ================= TRANSIENT HUD ALERT ================= */
              <motion.div
                key="hud"
                initial={{ opacity: 0, scale: 0.92 }}
                animate={{ opacity: 1, scale: 1 }}
                exit={{ opacity: 0, scale: 0.92 }}
                transition={{ duration: 0.16 }}
                className="w-full h-full px-3.5 flex items-center justify-between gap-3"
              >
                {hudAlert.type === "charging" && (
                  <>
                    <div className="flex items-center gap-2">
                      <BatteryCharging className="w-4 h-4 text-[#30D158]" />
                      <span className="text-[12px] font-medium text-white/90">
                        Charging
                      </span>
                    </div>
                    <span className="text-[13px] font-semibold text-[#30D158] tabular-nums">
                      {hudAlert.percent}%
                    </span>
                  </>
                )}

                {hudAlert.type === "volume" && (
                  <>
                    <div className="flex items-center gap-2">
                      {hudAlert.muted || hudAlert.percent === 0 ? (
                        <VolumeX className="w-4 h-4 text-white/60" />
                      ) : (
                        <Volume2 className="w-4 h-4 text-white" />
                      )}
                      <span className="text-[11.5px] font-medium text-white/80">
                        Volume
                      </span>
                    </div>
                    <div className="flex items-center gap-2 flex-1 max-w-[125px]">
                      <div className="flex-1 h-1.5 rounded-full bg-white/20 overflow-hidden">
                        <div
                          className="h-full rounded-full bg-white transition-all duration-150"
                          style={{ width: `${hudAlert.percent}%` }}
                        />
                      </div>
                      <span className="text-[11px] font-medium text-white/80 tabular-nums w-7 text-right">
                        {hudAlert.percent}%
                      </span>
                    </div>
                  </>
                )}

                {hudAlert.type === "timerDone" && (
                  <>
                    <div className="flex items-center gap-2">
                      <CheckCircle2 className="w-4 h-4 text-[#FF9F0A]" />
                      <span className="text-[12.5px] font-semibold text-[#FF9F0A]">
                        Timer Selesai!
                      </span>
                    </div>
                    <span className="text-[11px] text-white/60">00:00</span>
                  </>
                )}

                {hudAlert.type === "fileAdded" && (
                  <>
                    <div className="flex items-center gap-2">
                      <FolderUp className="w-4 h-4 text-[#64D2FF]" />
                      <span className="text-[12px] font-medium text-white">
                        {hudAlert.count} file disimpan ke Shelf
                      </span>
                    </div>
                  </>
                )}
              </motion.div>
            ) : (
              /* ================= COMPACT PILL ================= */
              <motion.div
                key="compact"
                initial={{ opacity: 0 }}
                animate={{ opacity: 1 }}
                exit={{ opacity: 0 }}
                transition={{ duration: 0.15 }}
                className="w-full h-full px-3 flex items-center justify-between"
              >
                {hasActiveMedia ? (
                  <>
                    {/* Left: Mini Album Art */}
                    <div className="flex items-center gap-2 min-w-0">
                      <div className="w-5 h-5 rounded-[6px] overflow-hidden shrink-0 bg-gradient-to-br from-rose-500 to-indigo-600 flex items-center justify-center ring-1 ring-white/15">
                        {media.artworkUrl ? (
                          <img
                            src={media.artworkUrl}
                            alt=""
                            className="w-full h-full object-cover"
                            draggable={false}
                          />
                        ) : (
                          <Disc3 className="w-3 h-3 text-white" />
                        )}
                      </div>
                      <span className="text-[11.5px] font-medium text-white/90 truncate max-w-[110px]">
                        {media.title}
                      </span>
                    </div>

                    {/* Right: Live Waveform */}
                    <Waveform
                      active={media.isPlaying}
                      compact
                      color={media.appName === "Spotify" ? "#1DB954" : "#FA586A"}
                    />
                  </>
                ) : hasActiveTimer ? (
                  <>
                    <div className="flex items-center gap-1.5 text-[#FF9F0A]">
                      <TimerIcon className="w-3.5 h-3.5" />
                      <span className="text-[11px] font-medium">
                        {timerMode === "timer" ? "Timer" : "Stopwatch"}
                      </span>
                    </div>
                    <span className="text-[13px] font-semibold text-[#FF9F0A] tabular-nums">
                      {timerMode === "timer"
                        ? formatTimer(timerRemainingSec)
                        : formatStopwatch(stopwatchMs)}
                    </span>
                  </>
                ) : (
                  /* Idle Authentic Dynamic Island Pill */
                  <>
                    <div className="flex items-center gap-2">
                      {/* Subtle iPhone TrueDepth camera lens detail */}
                      <span className="w-2.5 h-2.5 rounded-full bg-[#11131a] ring-1 ring-white/[0.08] flex items-center justify-center">
                        <span className="w-1 h-1 rounded-full bg-[#1e2942]/80" />
                      </span>
                      <span className="text-[11.5px] font-medium text-white/80 tabular-nums">
                        {nowClock}
                      </span>
                    </div>

                    <div className="flex items-center gap-2">
                      {shelfFiles.length > 0 && (
                        <span className="flex items-center gap-0.5 text-[10px] font-medium text-[#64D2FF]">
                          <Inbox className="w-3 h-3" />
                          {shelfFiles.length}
                        </span>
                      )}
                      {stats.batteryPercent !== null && (
                        <span
                          className={`text-[10.5px] font-medium tabular-nums ${
                            stats.isCharging
                              ? "text-[#30D158]"
                              : stats.batteryPercent <= 20
                                ? "text-[#FF453A]"
                                : "text-white/55"
                          }`}
                        >
                          {stats.isCharging ? "⚡" : ""}
                          {stats.batteryPercent}%
                        </span>
                      )}
                    </div>
                  </>
                )}
              </motion.div>
            )}
          </AnimatePresence>
        </motion.div>

        {/* Detached Satellite Bubble (when BOTH Music + Timer are active simultaneously!) */}
        <AnimatePresence>
          {showSplitSatellite && (
            <motion.button
              type="button"
              onClick={() => {
                setActiveTab("timer");
                setExpanded(true);
              }}
              initial={{ opacity: 0, scale: 0.4, x: -16 }}
              animate={{ opacity: 1, scale: 1, x: 0 }}
              exit={{ opacity: 0, scale: 0.4, x: -16 }}
              transition={SPRING}
              className="island-pill w-[36px] h-[36px] rounded-full flex items-center justify-center text-[#FF9F0A]"
              title="Timer aktif"
            >
              <TimerIcon className="w-4 h-4 animate-pulse" />
            </motion.button>
          )}
        </AnimatePresence>
      </div>
    </div>
  );
}
