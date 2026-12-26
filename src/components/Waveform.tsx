import { motion } from "framer-motion";

interface WaveformProps {
  active: boolean;
  compact?: boolean;
  color?: string;
}

const BARS_COMPACT = [0.4, 0.9, 0.6, 1.0, 0.5];
const BARS_FULL = [0.35, 0.85, 0.55, 1.0, 0.7, 0.45];

export function Waveform({
  active,
  compact = false,
  color = "#FA586A",
}: WaveformProps) {
  const bars = compact ? BARS_COMPACT : BARS_FULL;
  const maxHeight = compact ? 13 : 18;
  const barWidth = compact ? 2 : 2.5;

  return (
    <div
      className="flex items-center justify-center gap-[2px]"
      style={{ height: maxHeight }}
    >
      {bars.map((peak, idx) => (
        <motion.span
          key={idx}
          className="rounded-full"
          style={{
            width: barWidth,
            backgroundColor: active ? color : "rgba(255,255,255,0.28)",
          }}
          animate={
            active
              ? {
                  height: [
                    maxHeight * 0.24,
                    maxHeight * peak,
                    maxHeight * (0.3 + ((idx * 17) % 5) * 0.1),
                    maxHeight * Math.min(1, peak + 0.15),
                    maxHeight * 0.24,
                  ],
                }
              : { height: 3 }
          }
          transition={
            active
              ? {
                  duration: 0.85 + idx * 0.11,
                  repeat: Infinity,
                  ease: "easeInOut",
                }
              : { duration: 0.25 }
          }
        />
      ))}
    </div>
  );
}
