import { Check, ClipboardPaste, Copy, ExternalLink, X } from "lucide-react";
import { useMemo, useState } from "react";
import { buildMultiOpggUrl, parsePastedIgns } from "../lib/opgg";

interface PasteIgnPanelProps {
  activeRegion: string;
  onOpenUrl: (url: string) => void;
  onCopyUrl: (url: string) => Promise<void>;
}

export function PasteIgnPanel({
  activeRegion,
  onOpenUrl,
  onCopyUrl,
}: PasteIgnPanelProps) {
  const [rawText, setRawText] = useState("");
  const [copied, setCopied] = useState(false);

  const parsedIds = useMemo(() => parsePastedIgns(rawText), [rawText]);
  const multiUrl = useMemo(
    () => buildMultiOpggUrl(activeRegion, parsedIds),
    [activeRegion, parsedIds]
  );

  const handlePasteFromClipboard = async () => {
    try {
      const text = await navigator.clipboard.readText();
      if (text) {
        setRawText(text);
      }
    } catch {
      // Clipboard permission may require manual Ctrl/Cmd+V in some WebView configs
    }
  };

  const handleCopy = async () => {
    if (!multiUrl) return;
    await onCopyUrl(multiUrl);
    setCopied(true);
    setTimeout(() => setCopied(false), 1800);
  };

  return (
    <section className="rounded-xl border border-slate-800/90 bg-[#121722] p-3.5 shadow-sm">
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <ClipboardPaste className="h-4 w-4 text-slate-400" />
          <h2 className="text-xs font-semibold uppercase tracking-wider text-slate-300">
            Instant Paste IGNs
          </h2>
        </div>

        <div className="flex items-center gap-1.5">
          <button
            type="button"
            onClick={handlePasteFromClipboard}
            className="rounded-md border border-slate-700/80 bg-slate-900 px-2 py-0.5 text-[11px] font-medium text-slate-300 transition hover:border-slate-600 hover:text-slate-100"
          >
            Paste
          </button>
          {rawText && (
            <button
              type="button"
              onClick={() => setRawText("")}
              title="Clear"
              className="rounded-md border border-slate-800 bg-slate-900/70 p-1 text-slate-400 transition hover:text-slate-200"
            >
              <X className="h-3 w-3" />
            </button>
          )}
        </div>
      </div>

      <textarea
        rows={3}
        value={rawText}
        onChange={(e) => setRawText(e.target.value)}
        placeholder={
          'Paste Ranked 5s copied IGNs, "Name #TAG joined the lobby", or comma/newline Name#Tag list...'
        }
        className="mt-2.5 w-full resize-none rounded-lg border border-slate-800 bg-[#0b0e14] px-2.5 py-2 font-mono text-[11px] text-slate-200 placeholder:text-slate-600 focus:border-amber-500/50 focus:outline-none"
      />

      {parsedIds.length > 0 && (
        <div className="mt-2 flex flex-wrap gap-1.5">
          {parsedIds.map((id) => (
            <span
              key={id}
              className="rounded-md border border-slate-700/80 bg-slate-900/90 px-2 py-0.5 font-mono text-[11px] text-slate-200"
            >
              {id}
            </span>
          ))}
        </div>
      )}

      <div className="mt-2.5 flex items-center gap-2">
        <button
          type="button"
          disabled={!multiUrl}
          onClick={() => multiUrl && onOpenUrl(multiUrl)}
          className="inline-flex flex-1 items-center justify-center gap-1.5 rounded-lg border border-amber-500/40 bg-amber-500/15 px-3 py-1.5 text-xs font-medium text-amber-300 transition hover:bg-amber-500/25 disabled:cursor-not-allowed disabled:border-slate-800 disabled:bg-slate-900/50 disabled:text-slate-600"
        >
          <ExternalLink className="h-3.5 w-3.5" />
          Open Pasted Multi-OP.GG {parsedIds.length > 0 ? `(${parsedIds.length})` : ""}
        </button>

        <button
          type="button"
          disabled={!multiUrl}
          onClick={handleCopy}
          className="inline-flex items-center justify-center gap-1 rounded-lg border border-slate-800 bg-slate-900 px-2.5 py-1.5 text-xs font-medium text-slate-300 transition hover:border-slate-700 disabled:cursor-not-allowed disabled:text-slate-600"
        >
          {copied ? (
            <Check className="h-3.5 w-3.5 text-emerald-400" />
          ) : (
            <Copy className="h-3.5 w-3.5" />
          )}
          Copy
        </button>
      </div>
    </section>
  );
}
