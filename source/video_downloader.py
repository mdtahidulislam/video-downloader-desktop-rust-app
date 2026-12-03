"""
Video Downloader (YouTube / Facebook / ar onek site) - yt-dlp diye cholay.
Run:  python video_downloader.py
Needs: Python 3.9+, ffmpeg (PATH e thakte hobe), pip install yt-dlp
"""
import os
import shutil
import subprocess
import sys
import threading
import tkinter as tk
from tkinter import filedialog, messagebox, ttk

try:
    import yt_dlp
except ImportError:
    yt_dlp = None

AUDIO_M4A = "Audio only (M4A - original quality)"
AUDIO_MP3 = "Audio only (MP3)"
AUDIO_OPTIONS = [AUDIO_M4A, AUDIO_MP3]
BEST = "Best available"


def _find_ffmpeg_dir():
    """Return directory containing ffmpeg.exe (bundled or on PATH), or None."""
    candidates = []
    if getattr(sys, "frozen", False):
        exe_dir = os.path.dirname(sys.executable)
        candidates.extend([
            exe_dir,
            os.path.join(exe_dir, "_internal"),
            getattr(sys, "_MEIPASS", ""),
        ])
    else:
        candidates.append(os.path.dirname(os.path.abspath(__file__)))
    for d in candidates:
        if d and os.path.isfile(os.path.join(d, "ffmpeg.exe")):
            return d
    which = shutil.which("ffmpeg")
    return os.path.dirname(which) if which else None


def format_for(q):
    """yt-dlp format selector for a quality choice."""
    if q == AUDIO_M4A:
        return "bestaudio[ext=m4a]/bestaudio"
    if q == AUDIO_MP3:
        return "bestaudio/best"
    if q == BEST:
        return (
            "bestvideo[ext=mp4][vcodec^=avc]+bestaudio[ext=m4a][acodec^=mp4a]/"
            "bestvideo[ext=mp4]+bestaudio[ext=m4a]/"
            "bestvideo+bestaudio/best[ext=mp4]/best"
        )
    h = int(q.replace("p", ""))
    return (
        f"bestvideo[height<={h}][ext=mp4][vcodec^=avc]+bestaudio[ext=m4a][acodec^=mp4a]/"
        f"bestvideo[height<={h}][ext=mp4]+bestaudio[ext=m4a]/"
        f"bestvideo[height<={h}]+bestaudio/"
        f"best[height<={h}][ext=mp4]/best[height<={h}]/best"
    )


def build_opts(q, out_dir, hook=None):
    """yt-dlp options. Video/audio streams are only copied (remuxed), never
    re-encoded, so the file keeps the exact quality the site serves."""
    opts = {
        "format": format_for(q),
        "outtmpl": os.path.join(out_dir, "%(title).150B [%(height)sp].%(ext)s"),
        "noplaylist": True,
        "progress_hooks": [hook] if hook else [],
        "merge_output_format": "mp4",
        "quiet": True,
        "no_warnings": True,
    }
    ffmpeg_dir = _find_ffmpeg_dir()
    if ffmpeg_dir:
        opts["ffmpeg_location"] = ffmpeg_dir
    if q in AUDIO_OPTIONS:
        opts["outtmpl"] = os.path.join(out_dir, "%(title).150B.%(ext)s")
    if q == AUDIO_MP3:
        opts["postprocessors"] = [{"key": "FFmpegExtractAudio",
                                   "preferredcodec": "mp3", "preferredquality": "320"}]
    elif q == AUDIO_M4A:
        opts["postprocessors"] = []  # keep the original audio stream as-is
    else:
        # Container change only (e.g. .webm -> .mp4); no re-encoding.
        opts["postprocessors"] = [{"key": "FFmpegVideoRemuxer",
                                   "preferedformat": "mp4"}]
    return opts


class App(tk.Tk):
    def __init__(self):
        super().__init__()
        self.title("Video Downloader")
        self.geometry("680x520")
        self.resizable(False, False)
        self.out_dir = tk.StringVar(value=os.path.join(os.path.expanduser("~"), "Downloads"))
        self.url = tk.StringVar()
        self.quality = tk.StringVar(value=BEST)
        self.formats_loaded = False
        self._build()
        self._check_env()

    # ---------- UI ----------
    def _build(self):
        pad = {"padx": 12, "pady": 6}
        ttk.Label(self, text="Video link (YouTube / Facebook):").pack(anchor="w", **pad)
        row = ttk.Frame(self)
        row.pack(fill="x", **pad)
        ttk.Entry(row, textvariable=self.url).pack(side="left", fill="x", expand=True)
        ttk.Button(row, text="Check quality", command=self.fetch_info).pack(side="left", padx=(8, 0))

        self.title_lbl = ttk.Label(self, text="", foreground="#555", wraplength=640)
        self.title_lbl.pack(anchor="w", **pad)

        row2 = ttk.Frame(self)
        row2.pack(fill="x", **pad)
        ttk.Label(row2, text="Quality:").pack(side="left")
        self.combo = ttk.Combobox(row2, textvariable=self.quality, state="readonly", width=24,
                                  values=[BEST, "2160p", "1440p", "1080p", "720p", "480p"] + AUDIO_OPTIONS)
        self.combo.pack(side="left", padx=8)

        row3 = ttk.Frame(self)
        row3.pack(fill="x", **pad)
        ttk.Label(row3, text="Save to:").pack(side="left")
        ttk.Entry(row3, textvariable=self.out_dir, width=55).pack(side="left", padx=8)
        ttk.Button(row3, text="Browse", command=self.pick_dir).pack(side="left")

        row4 = ttk.Frame(self)
        row4.pack(fill="x", **pad)
        self.dl_btn = ttk.Button(row4, text="Download", command=self.start_download)
        self.dl_btn.pack(side="left")
        ttk.Button(row4, text="Update downloader engine", command=self.update_engine).pack(side="left", padx=8)

        self.bar = ttk.Progressbar(self, maximum=100)
        self.bar.pack(fill="x", **pad)
        self.status = ttk.Label(self, text="Ready")
        self.status.pack(anchor="w", padx=12)

        self.log = tk.Text(self, height=12, state="disabled", bg="#111", fg="#ddd")
        self.log.pack(fill="both", expand=True, **pad)

    def _check_env(self):
        if yt_dlp is None:
            self.write("yt-dlp install nai. Run: pip install yt-dlp")
        if not _find_ffmpeg_dir():
            self.write("WARNING: ffmpeg paoa jayni. 1080p+ video r audio merge korte ffmpeg lagbe.")

    # ---------- helpers ----------
    def write(self, msg):
        def _w():
            self.log.configure(state="normal")
            self.log.insert("end", msg + "\n")
            self.log.see("end")
            self.log.configure(state="disabled")
        self.after(0, _w)

    def set_status(self, msg):
        self.after(0, lambda: self.status.configure(text=msg))

    def pick_dir(self):
        d = filedialog.askdirectory(initialdir=self.out_dir.get())
        if d:
            self.out_dir.set(d)

    # ---------- fetch available qualities ----------
    def fetch_info(self):
        if not self._ready():
            return
        threading.Thread(target=self._fetch_info, daemon=True).start()

    def _fetch_info(self):
        self.set_status("Checking...")
        try:
            with yt_dlp.YoutubeDL({"quiet": True, "noplaylist": True}) as ydl:
                info = ydl.extract_info(self.url.get().strip(), download=False)
            heights = sorted({f["height"] for f in info.get("formats", [])
                              if f.get("height") and f.get("vcodec") != "none"}, reverse=True)
            values = [BEST] + [f"{h}p" for h in heights] + AUDIO_OPTIONS
            self.after(0, lambda: self.combo.configure(values=values))
            self.after(0, lambda: self.title_lbl.configure(text=info.get("title", "")))
            self.write("Available: " + ", ".join(f"{h}p" for h in heights))
            self.set_status("Ready")
        except Exception as e:  # noqa
            self.write(f"Error: {e}")
            self.set_status("Failed to read link")

    # ---------- download ----------
    def _ready(self):
        if yt_dlp is None:
            messagebox.showerror("Missing", "pip install yt-dlp")
            return False
        if not self.url.get().strip():
            messagebox.showwarning("Link", "Age link paste korun")
            return False
        return True

    def start_download(self):
        if not self._ready():
            return
        self.dl_btn.configure(state="disabled")
        threading.Thread(target=self._download, daemon=True).start()

    def _hook(self, d):
        if d["status"] == "downloading":
            total = d.get("total_bytes") or d.get("total_bytes_estimate") or 0
            if total:
                pct = d["downloaded_bytes"] * 100 / total
                self.after(0, lambda: self.bar.configure(value=pct))
            self.set_status(f"Downloading... {d.get('_percent_str', '').strip()}  {d.get('_speed_str', '').strip()}")
        elif d["status"] == "finished":
            self.set_status("Processing (merging audio + video)...")

    def _download(self):
        opts = build_opts(self.quality.get(), self.out_dir.get(), self._hook)
        try:
            with yt_dlp.YoutubeDL(opts) as ydl:
                ydl.download([self.url.get().strip()])
            self.write("Done!")
            self.set_status("Done")
            self.after(0, lambda: self.bar.configure(value=100))
        except Exception as e:  # noqa
            self.write(f"Error: {e}")
            self.write("Tip: 'Update downloader engine' chepe abar try korun.")
            self.set_status("Failed")
        finally:
            self.after(0, lambda: self.dl_btn.configure(state="normal"))

    # ---------- keep working after site changes ----------
    def update_engine(self):
        if getattr(sys, "frozen", False):
            self.write("Standalone .exe mode: built-in yt-dlp cannot be updated via pip.")
            self.set_status("Standalone .exe mode")
            return

        def run():
            self.set_status("Updating yt-dlp...")
            try:
                out = subprocess.run([sys.executable, "-m", "pip", "install", "-U", "yt-dlp"],
                                     capture_output=True, text=True)
                self.write(out.stdout[-400:] or out.stderr[-400:])
                self.set_status("Updated. App restart korun.")
            except Exception as e:  # noqa
                self.write(f"Update failed: {e}")
        threading.Thread(target=run, daemon=True).start()


if __name__ == "__main__":
    App().mainloop()
