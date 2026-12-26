import {
  ExternalLink,
  File,
  FileCode2,
  FileImage,
  FileText,
  Folder,
  FolderOpen,
  Inbox,
  Trash2,
  X,
} from "lucide-react";
import { ShelfFile } from "../types";

interface ShelfViewProps {
  files: ShelfFile[];
  isDraggingOver: boolean;
  onOpen: (path: string) => void;
  onReveal: (path: string) => void;
  onRemove: (path: string) => void;
  onClearAll: () => void;
}

function FileIcon({ file }: { file: ShelfFile }) {
  if (file.isDir) return <Folder className="w-4 h-4 text-[#64D2FF]" />;
  if (["png", "jpg", "jpeg", "webp", "gif", "svg"].includes(file.extension)) {
    return <FileImage className="w-4 h-4 text-[#FF9F0A]" />;
  }
  if (["rs", "ts", "tsx", "js", "py", "json", "html", "css"].includes(file.extension)) {
    return <FileCode2 className="w-4 h-4 text-[#30D158]" />;
  }
  if (["pdf", "md", "txt", "doc", "docx"].includes(file.extension)) {
    return <FileText className="w-4 h-4 text-[#BF5AF2]" />;
  }
  return <File className="w-4 h-4 text-white/70" />;
}

export function ShelfView({
  files,
  isDraggingOver,
  onOpen,
  onReveal,
  onRemove,
  onClearAll,
}: ShelfViewProps) {
  if (isDraggingOver) {
    return (
      <div className="h-[126px] rounded-2xl border-2 border-dashed border-[#0A84FF] bg-[#0A84FF]/15 flex flex-col items-center justify-center gap-1.5 transition-all">
        <Inbox className="w-6 h-6 text-[#64D2FF] animate-bounce" />
        <p className="text-[13px] font-semibold text-white">Lepas file di sini</p>
        <p className="text-[11px] text-white/60">
          Simpan sementara di Dynamic Island Shelf
        </p>
      </div>
    );
  }

  if (files.length === 0) {
    return (
      <div className="h-[126px] rounded-2xl border border-dashed border-white/15 bg-white/[0.03] flex flex-col items-center justify-center text-center px-4">
        <Inbox className="w-5 h-5 text-white/40 mb-1.5" />
        <p className="text-[12.5px] font-medium text-white/80">
          AirDrop-Style File Shelf
        </p>
        <p className="text-[11px] text-white/45 mt-0.5">
          Tarik & lepas (drag & drop) file dari Finder / Explorer ke Dynamic Island
        </p>
      </div>
    );
  }

  return (
    <div className="flex flex-col h-[126px]">
      <div className="flex items-center justify-between mb-1.5 px-0.5">
        <span className="text-[10.5px] font-medium text-white/50">
          {files.length} item di Shelf
        </span>
        <button
          type="button"
          onClick={onClearAll}
          className="flex items-center gap-1 text-[10.5px] text-white/45 hover:text-[#FF453A] transition-colors"
        >
          <Trash2 className="w-3 h-3" />
          Bersihkan
        </button>
      </div>

      <div className="flex-1 overflow-y-auto shelf-scroll space-y-1 pr-0.5">
        {files.map((file) => (
          <div
            key={file.path}
            className="group flex items-center gap-2 px-2 py-1.5 rounded-xl bg-white/[0.06] hover:bg-white/[0.11] border border-white/[0.06] transition-colors"
          >
            <div className="w-7 h-7 rounded-lg bg-white/[0.07] flex items-center justify-center shrink-0">
              <FileIcon file={file} />
            </div>
            <div className="min-w-0 flex-1">
              <p className="text-[12px] font-medium text-white truncate leading-tight">
                {file.name}
              </p>
              <p className="text-[10px] text-white/45 leading-tight mt-0.5">
                {file.sizeLabel}
              </p>
            </div>
            <div className="flex items-center gap-0.5 opacity-75 group-hover:opacity-100">
              <button
                type="button"
                onClick={() => onOpen(file.path)}
                title="Buka file"
                className="p-1 rounded-lg hover:bg-white/15 text-white/80 hover:text-white"
              >
                <ExternalLink className="w-3.5 h-3.5" />
              </button>
              <button
                type="button"
                onClick={() => onReveal(file.path)}
                title="Tampilkan di folder"
                className="p-1 rounded-lg hover:bg-white/15 text-white/80 hover:text-white"
              >
                <FolderOpen className="w-3.5 h-3.5" />
              </button>
              <button
                type="button"
                onClick={() => onRemove(file.path)}
                title="Hapus dari shelf"
                className="p-1 rounded-lg hover:bg-[#FF453A]/20 text-white/60 hover:text-[#FF453A]"
              >
                <X className="w-3.5 h-3.5" />
              </button>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
