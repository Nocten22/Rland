import { Disc3, Pause, Play, SkipBack, SkipForward } from "lucide-react";
import { MediaState } from "../types";
import { Waveform } from "./Waveform";

interface MediaViewProps {
  media: MediaState;
  onControl: (action: "play_pause" | "next" | "prev") => void;
}

function formatTime(sec: number): string {
  if (!Number.isFinite(sec) || sec < 0) return "0:00";
  const m = Math.floor(sec / 60);
  const s = Math.floor(sec % 60);
  return `${m}:${s.toString().padStart(2, "0")}`;
}

export function MediaView({ media, onControl }: MediaViewProps) {
  const progress =
    media.durationSec > 0
      ? Math.min(100, Math.max(0, (media.positionSec / media.durationSec) * 100))
      : 0;
  const remaining = Math.max(0, media.durationSec - media.positionSec);

  if (!media.active) {
    return (
      <div className="flex flex-col items-center justify-center h-[126px] text-center px-4">
        <div className="w-10 h-10 rounded-2xl bg-white/[0.06] border border-white/10 flex items-center justify-center mb-2">
          <Disc3 className="w-5 h-5 text-white/40" />
        </div>
        <p className="text-[13px] font-medium text-white/85">Not Playing</p>
        <p className="text-[11px] text-white/45 mt-0.5">
          Putar lagu di Spotify, Apple Music, atau YouTube di browser
        </p>
      </div>
    );
  }

  return (
    <div className="flex flex-col justify-between h-[126px] pt-1 pb-0.5">
      {/* Top row: Album Art + Track Info + Live Waveform */}
      <div className="flex items-center gap-3">
        <div className="relative w-12 h-12 rounded-[13px] overflow-hidden shrink-0 bg-gradient-to-br from-rose-500/80 via-fuchsia-600/80 to-indigo-600/80 shadow-lg ring-1 ring-white/15 flex items-center justify-center">
          {media.artworkUrl ? (
            <img
              src={media.artworkUrl}
              alt={media.album}
              className="w-full h-full object-cover"
              draggable={false}
            />
          ) : (
            <Disc3 className="w-6 h-6 text-white/90" />
          )}
        </div>

        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-1.5">
            <p className="text-[14px] font-semibold text-white truncate leading-tight">
              {media.title || "Unknown Track"}
            </p>
          </div>
          <p className="text-[12px] text-white/55 truncate mt-0.5 leading-tight">
            {media.artist || media.appName}
          </p>
        </div>

        <div className="shrink-0 pr-1">
          <Waveform
            active={media.isPlaying}
            color={media.appName === "Spotify" ? "#1DB954" : "#FA586A"}
          />
        </div>
      </div>

      {/* Progress Bar */}
      <div className="flex items-center gap-2 mt-2">
        <span className="text-[10px] font-medium text-white/45 tabular-nums w-8 text-right">
          {formatTime(media.positionSec)}
        </span>
        <div className="flex-1 h-[4px] rounded-full bg-white/15 overflow-hidden">
          <div
            className="h-full rounded-full bg-white/90 transition-all duration-500"
            style={{ width: `${progress}%` }}
          />
        </div>
        <span className="text-[10px] font-medium text-white/45 tabular-nums w-8">
          -{formatTime(remaining)}
        </span>
      </div>

      {/* Playback Controls */}
      <div className="flex items-center justify-center gap-7 mt-1">
        <button
          type="button"
          onClick={() => onControl("prev")}
          className="text-white/80 hover:text-white active:scale-90 transition-all p-1.5 rounded-full hover:bg-white/10"
          aria-label="Previous"
        >
          <SkipBack className="w-5 h-5 fill-current" />
        </button>

        <button
          type="button"
          onClick={() => onControl("play_pause")}
          className="w-9 h-9 rounded-full bg-white text-black flex items-center justify-center hover:bg-white/90 active:scale-90 transition-all shadow-md"
          aria-label={media.isPlaying ? "Pause" : "Play"}
        >
          {media.isPlaying ? (
            <Pause className="w-4 h-4 fill-current" />
          ) : (
            <Play className="w-4 h-4 fill-current ml-0.5" />
          )}
        </button>

        <button
          type="button"
          onClick={() => onControl("next")}
          className="text-white/80 hover:text-white active:scale-90 transition-all p-1.5 rounded-full hover:bg-white/10"
          aria-label="Next"
        >
          <SkipForward className="w-5 h-5 fill-current" />
        </button>
      </div>
    </div>
  );
}
