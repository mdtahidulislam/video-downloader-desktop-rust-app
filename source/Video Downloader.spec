# -*- mode: python ; coding: utf-8 -*-
# Single-file build: double-click build.bat (puts "Video Downloader.exe" in the folder above).
# Manual: python -m PyInstaller --noconfirm --distpath .. "Video Downloader.spec"
# Bundles the mini ffmpeg from ffmpeg-mini\ffmpeg.exe (see ffmpeg-mini\build_ffmpeg_mini.sh).
import ast
import os
import shutil

import yt_dlp
from PyInstaller.utils.hooks import collect_submodules

FFMPEG = os.path.join(SPECPATH, 'ffmpeg-mini', 'ffmpeg.exe')
if not os.path.isfile(FFMPEG):
    raise SystemExit('Missing ' + FFMPEG + ' - build it with ffmpeg-mini/build_ffmpeg_mini.sh first')


def stripped_yt_dlp_copy():
    """Copy the installed yt-dlp and drop the _TESTS/_WEBPAGE_TESTS example data
    from every site extractor (only yt-dlp's own test suite uses it). Saves ~1 MB;
    all ~1800 sites stay supported."""
    dst_root = os.path.join(workpath, 'yt_dlp_stripped')
    dst = os.path.join(dst_root, 'yt_dlp')
    shutil.rmtree(dst_root, ignore_errors=True)
    shutil.copytree(os.path.dirname(yt_dlp.__file__), dst,
                    ignore=shutil.ignore_patterns('__pycache__', '__pyinstaller'))
    test_attrs = {'_TESTS', '_TEST', '_WEBPAGE_TESTS'}
    ext_dir = os.path.join(dst, 'extractor')
    paths = [os.path.join(r, fn) for r, _, fns in os.walk(ext_dir) for fn in fns
             if fn.endswith('.py') and fn != 'common.py']
    for path in paths:
        with open(path, encoding='utf-8') as f:
            tree = ast.parse(f.read())
        changed = False
        for node in ast.walk(tree):
            if isinstance(node, ast.ClassDef):
                body = [n for n in node.body
                        if not (isinstance(n, ast.Assign)
                                and any(isinstance(t, ast.Name) and t.id in test_attrs for t in n.targets))]
                if len(body) != len(node.body):
                    node.body = body or [ast.Pass()]
                    changed = True
        if changed:
            code = ast.unparse(tree)
            compile(code, path, 'exec')  # fail the build loudly if anything is off
            with open(path, 'w', encoding='utf-8') as f:
                f.write(code)
    return dst_root


YT_DLP_ROOT = stripped_yt_dlp_copy()

# yt-dlp ships a PyInstaller hook package; it is build-time only.
hiddenimports = [m for m in collect_submodules('yt_dlp') if not m.startswith('yt_dlp.__pyinstaller')]

# Things this app never uses: build tools pulled in via yt-dlp's hook, and
# standard-library parts (sqlite3 is optional in yt-dlp: only for --cookies-from-browser).
excludes = ['PyInstaller', 'pefile', 'packaging', 'altgraph', 'pkg_resources',
            'sqlite3', 'unittest', 'pydoc', 'doctest', 'xmlrpc', 'pdb', 'multiprocessing',
            'lib2to3', 'setuptools', 'pip', 'distutils', 'tkinter.tix']

a = Analysis(
    ['video_downloader.py'],
    pathex=[YT_DLP_ROOT],
    binaries=[(FFMPEG, '.')],
    datas=[],
    hiddenimports=hiddenimports,
    hookspath=[],
    hooksconfig={},
    runtime_hooks=[],
    excludes=excludes,
    noarchive=False,
    optimize=0,
)

# Make sure the stripped copy (not site-packages) is what got packed.
_ext = [src for name, src, _ in a.pure if name == 'yt_dlp.extractor.generic']
if not _ext or not os.path.normcase(os.path.realpath(_ext[0])).startswith(os.path.normcase(os.path.realpath(YT_DLP_ROOT))):
    raise SystemExit('yt-dlp was picked up from %r instead of the stripped copy' % (_ext,))

# Tcl's time-zone database is only used by Tcl's [clock] command, which this UI never calls.
a.datas = [d for d in a.datas if '_tcl_data/tzdata/' not in d[0].replace('\\', '/')]

pyz = PYZ(a.pure)

exe = EXE(
    pyz,
    a.scripts,
    a.binaries,
    a.datas,
    [],
    name='Video Downloader',
    debug=False,
    bootloader_ignore_signals=False,
    strip=False,
    upx=False,
    runtime_tmpdir=None,
    console=False,
    disable_windowed_traceback=False,
    argv_emulation=False,
    target_arch=None,
    codesign_identity=None,
    entitlements_file=None,
)
