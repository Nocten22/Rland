export interface MediaState {
  active: boolean;
  appName: string;
  title: string;
  artist: string;
  album: string;
  isPlaying: boolean;
  positionSec: number;
  durationSec: number;
  artworkUrl: string | null;
}

export interface SystemStats {
  cpuPercent: number;
  ramPercent: number;
  ramUsedGb: number;
  ramTotalGb: number;
  batteryPercent: number | null;
  isCharging: boolean;
  onAcPower: boolean;
  volumePercent: number;
  isMuted: boolean;
  platform: string;
}

export interface ShelfFile {
  path: string;
  name: string;
  extension: string;
  sizeBytes: number;
  sizeLabel: string;
  isDir: boolean;
}

export type IslandTab = "media" | "timer" | "system" | "shelf";

export type HudAlert =
  | { type: "charging"; percent: number }
  | { type: "volume"; percent: number; muted: boolean }
  | { type: "timerDone" }
  | { type: "fileAdded"; count: number };
