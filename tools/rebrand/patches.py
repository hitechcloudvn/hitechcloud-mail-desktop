# SPDX-License-Identifier: GPL-3.0-or-later
#
# HiTechCloud Mail: the repository-specific part of the rebrand (see rebrand.py).
# Each change is a plain text replacement or a small edit that is skipped, with a
# warning, when upstream has changed the spot it applies to, so a rerun after an
# upstream merge never breaks silently: read the warnings.

import re
import shutil
from pathlib import Path

WARNINGS = []


def warn(msg):
    WARNINGS.append(msg)
    print(f"warning: {msg}")


def edit(root: Path, rel: str, old: str, new: str, regex=False, count=0, optional=False):
    """Replaces `old` by `new` in `rel`. Quiet when `new` is already there (a rerun)."""
    path = root / rel
    if not path.exists():
        if not optional:
            warn(f"{rel}: missing")
        return
    text = path.read_text(encoding="utf-8")
    if regex:
        out, n = re.subn(old, new, text, count=count, flags=re.M)
    else:
        n = text.count(old)
        out = text.replace(old, new) if n else text
    if n == 0:
        if (regex or new not in text) and not optional:
            warn(f"{rel}: not found: {old[:70]!r}")
        return
    path.write_text(out, encoding="utf-8")


def remove(root: Path, rel: str):
    path = root / rel
    if path.is_dir():
        shutil.rmtree(path)
    elif path.exists():
        path.unlink()


# --------------------------------------------------------------------------------------
# Every repository.

RUNNERS = [
    (r"blacksmith-\d+vcpu-ubuntu-(\d{2})(\d{2})-arm", r"ubuntu-\1.\2-arm"),
    (r"blacksmith-\d+vcpu-ubuntu-(\d{2})(\d{2})", r"ubuntu-\1.\2"),
    (r"blacksmith-\d+vcpu-macos-(\d+)", r"macos-\1"),
    (r"blacksmith-\d+vcpu-windows-(\d{4})", r"windows-\1"),
]

BOT_NAME = "github-actions[bot]"
BOT_EMAIL = "41898828+github-actions[bot]@users.noreply.github.com"


def workflows(root: Path):
    wf = root / ".github" / "workflows"
    if not wf.is_dir():
        return
    for p in sorted(wf.glob("*.yml")):
        text = p.read_text(encoding="utf-8")
        out = text
        for pat, rep in RUNNERS:
            out = re.sub(pat, rep, out)
        # Upstream's maintainer identity on release commits: the Actions bot instead.
        out = out.replace('git config user.name "Luan Gjokaj"', f'git config user.name "{BOT_NAME}"')
        out = re.sub(r'git config user\.email "[^"]*luangjokaj[^"]*"',
                     f'git config user.email "{BOT_EMAIL}"', out)
        if out != text:
            p.write_text(out, encoding="utf-8")


def fork_notice(root: Path, upstream: str, label: str):
    """The fork notice at the top of README.md, kept by the rebrand (hitechcloud:keep)."""
    readme = root / "README.md"
    if not readme.exists():
        return
    text = readme.read_text(encoding="utf-8")
    if "CHANGES-HITECHCLOUD.md" in text:
        return
    banner = (
        "<!-- hitechcloud:keep -->\n"
        f"> **HiTechCloud Mail** is a modified version of [{label}](https://github.com/nimbra-mail/{upstream}) "
        "by Luan Gjokaj and the Nimbra contributors, rebranded by [HiTechCloud](https://hitechcloud.vn). "
        "It keeps upstream's license (GPL-3.0-or-later, [LICENSE](LICENSE)) and full history; what "
        "changed is in [CHANGES-HITECHCLOUD.md](CHANGES-HITECHCLOUD.md) and [NOTICE](NOTICE).\n"
        "<!-- /hitechcloud:keep -->\n\n"
    )
    if text.startswith("# "):
        i = text.index("\n") + 1
        text = text[:i] + "\n" + banner + text[i:].lstrip("\n")
    else:
        text = banner + text
    readme.write_text(text, encoding="utf-8")


def before(repo: str, root: Path):
    pass


def after(repo: str, root: Path):
    workflows(root)
    {"core": core, "desktop": desktop, "android": android, "ios": ios, "tap": tap}[repo](root)
    if WARNINGS:
        print(f"{len(WARNINGS)} warnings: check the patches in tools/rebrand/patches.py")


# --------------------------------------------------------------------------------------
# hitechcloud-mail-desktop-core (from nimbra-mail/core)

def core(root: Path):
    fork_notice(root, "core", "Nimbra core")
    # Upstream's showcase picture carries Nimbra's icon and name: dropped.
    remove(root, ".github/assets/showcase.png")
    edit(root, "README.md", r'<p align="center">\s*<img src="\.github/assets/showcase\.png"[^>]*>\s*</p>\n\n?',
         "", regex=True, optional=True)
    # The phone setup file's 8-byte magic (it was the old name and "/1").
    edit(root, "crates/hitechcloud-mail-core/src/phone_setup.rs",
         'const MAGIC: &[u8; 8] = b"HITECHCLOUD_MAIL/1";', 'const MAGIC: &[u8; 8] = b"HITECH/1";')
    # Releases: versions may carry a suffix (0.1.132-hitechcloud.1), and the release
    # runs with the workflow's own token unless a RELEASE_TOKEN is given.
    rel = "scripts/release"
    edit(root, rel,
         r'[[ "$VERSION" =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]]',
         r'[[ "$VERSION" =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-[0-9A-Za-z.-]+)?$ ]]')
    edit(root, rel,
         'new = tuple(int(x) for x in sys.argv[1].split("."))\n'
         'last = tuple(int(x) for x in sys.argv[2].split(".")) if sys.argv[2] else None\n'
         'sys.exit(0 if last is None or new > last else 1)',
         '# Semantic versions: 0.1.132-hitechcloud.2 is newer than 0.1.132-hitechcloud.1, and\n'
         '# a first 0.1.132-hitechcloud.1 is newer than the upstream 0.1.132 it is built on.\n'
         'def key(v):\n'
         '    base, _, pre = v.partition("-")\n'
         '    nums = tuple(int(x) for x in base.split("."))\n'
         '    if not pre:\n'
         '        return nums, (1,)\n'
         '    parts = tuple((0, int(p), "") if p.isdigit() else (1, 0, p) for p in pre.split("."))\n'
         '    return nums, (0,) + parts\n'
         'new = key(sys.argv[1])\n'
         'last = key(sys.argv[2]) if sys.argv[2] else None\n'
         'if last and "-" not in sys.argv[2] and "-" in sys.argv[1] and new[0] == last[0]:\n'
         '    sys.exit(0)\n'
         'sys.exit(0 if last is None or new > last else 1)')
    wf = ".github/workflows/release.yml"
    edit(root, wf,
         '''      - name: RELEASE_TOKEN is set
        env:
          RELEASE_TOKEN: ${{ secrets.RELEASE_TOKEN }}
        run: |
          if [ -z "$RELEASE_TOKEN" ]; then
            echo "::error::Add the RELEASE_TOKEN secret to the release environment (docs/releasing.md)."
            exit 1
          fi
''',
         '''      - name: RELEASE_TOKEN or the workflow's token
        env:
          RELEASE_TOKEN: ${{ secrets.RELEASE_TOKEN }}
        run: |
          if [ -z "$RELEASE_TOKEN" ]; then
            echo "::notice::No RELEASE_TOKEN: the workflow's own token pushes the release commit and tag."
          fi
''')
    edit(root, wf, "token: ${{ secrets.RELEASE_TOKEN }}",
         "token: ${{ secrets.RELEASE_TOKEN || github.token }}")
    edit(root, wf, "GH_TOKEN: ${{ secrets.RELEASE_TOKEN }}",
         "GH_TOKEN: ${{ secrets.RELEASE_TOKEN || github.token }}")
    edit(root, wf, '''if [[ ! "$VERSION" =~ ^(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)$ ]]; then
            echo "::error::The version must be X.Y.Z, like 0.2.0 (no v)."''',
         '''if [[ ! "$VERSION" =~ ^(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)(-[0-9A-Za-z.-]+)?$ ]]; then
            echo "::error::The version must be X.Y.Z or X.Y.Z-suffix, like 0.1.132-hitechcloud.1 (no v)."''')
    edit(root, wf, "description: Version to release, X.Y.Z (no v)",
         "description: Version to release, X.Y.Z or X.Y.Z-hitechcloud.N (no v)")


# --------------------------------------------------------------------------------------
# hitechcloud-mail-desktop (from nimbra-mail/desktop)

def desktop(root: Path):
    import subprocess
    import uuid

    # 1. The binary, the packages, folders and the URL scheme are hitechcloud-mail. The
    # generic rules give the lone lowercase name as one word (hitechcloudmail) so that
    # identifiers stay valid; here it becomes hitechcloud-mail wherever it is a name of a
    # file, a package, a folder, a scheme or a key, never in code or in JavaScript.
    import rebrand as rb

    files = subprocess.run(["git", "-C", str(root), "ls-files", "-z"], capture_output=True,
                           text=True, check=True).stdout.split("\0")
    lone = re.compile(
        r"(?<![\w.{])hitechcloudmail\b(?!\})"
        r"(?=(?:\.(?:log|json|AppImage|tar|old|new|cmake|ico|exe|deb|rpm|asc|sources|repo|slide)\b)"
        r"|[^.\w]|\.(?![A-Za-z_])|$)"
    )
    skip_suffix = {".html", ".js", ".png", ".ico", ".icns", ".webp", ".wav", ".caf", ".ttf",
                   ".gpg", ".jar"}
    for rel in files:
        if not rel or rb.kept(rel) or Path(rel).suffix in skip_suffix:
            continue
        path = root / rel
        if not path.is_file():
            continue
        try:
            text = path.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            continue
        if "hitechcloudmail" not in text:
            continue
        if path.suffix in (".rs", ".m"):
            out = "".join(
                lone.sub(rb.KEBAB, chunk) if kind != "code" else chunk
                for kind, chunk in rb.segments_c(text)
            )
        else:
            out = lone.sub(rb.KEBAB, text)
        if out != text:
            path.write_text(out, encoding="utf-8")

    # A test's bus name that only looks like the app's.
    edit(root, "src/webview/wpe/mod.rs", '"xcom.riangle.hitechcloudmail.Sandboxed.WebProcess-1"',
         '"xvn.hitechcloud.mail.Sandboxed.WebProcess-1"')

    # 2. Names people read in the installers and bundles: "HiTechCloud Mail".
    iss = root / "windows" / "installer.iss"
    if iss.exists():
        text = iss.read_text(encoding="utf-8")
        text = re.sub(r"HiTechCloudMail(?![.\-\w])", "HiTechCloud Mail", text)
        iss.write_text(text, encoding="utf-8")
    for key in ("CFBundleName", "CFBundleDisplayName"):
        edit(root, "scripts/bundle-macos.sh",
             f"<key>{key}</key><string>HiTechCloudMail</string>",
             f"<key>{key}</key><string>HiTechCloud Mail</string>")
    # Windows: upstream's installer id and toast activator class are Nimbra's own: new ones,
    # so the two apps never take each other's place.
    for old, new in [("EA2C3455-42BF-4AAB-B57E-AB229B114049", "5D7C1E0B-6A2F-4C38-9E41-2B8F0A6D93C7"),
                     ("4F72E309-55FE-42F5-8C60-0CA184233428", "8B3E6D14-2C9A-4F70-B5D2-7E1A9C04F68B")]:
        for rel in files:
            if not rel or rb.kept(rel):
                continue
            p = root / rel
            if not p.is_file() or p.suffix in skip_suffix:
                continue
            try:
                t = p.read_text(encoding="utf-8")
            except UnicodeDecodeError:
                continue
            u128 = "0x" + old.lower().replace("-", "_", 0)
            parts = old.lower().split("-")
            rust_old = f"0x{parts[0]}_{parts[1]}_{parts[2]}_{parts[3]}_{parts[4]}"
            nparts = new.lower().split("-")
            rust_new = f"0x{nparts[0]}_{nparts[1]}_{nparts[2]}_{nparts[3]}_{nparts[4]}"
            t2 = t.replace(old, new).replace(old.lower(), new.lower()).replace(rust_old, rust_new)
            if t2 != t:
                p.write_text(t2, encoding="utf-8")

    # 3. Only HiTechCloud's own icon: upstream's alternate icons are its logo's variants.
    alternates = ["daybreak", "borealis", "ember", "tide", "graphite", "paper", "full-moon",
                  "synthwave", "sakura", "spectrum", "luxe", "blue-moon", "lunar-tide",
                  "starlight"]
    app_icon = root / "src" / "app_icon.rs"
    if app_icon.exists():
        text = app_icon.read_text(encoding="utf-8")
        for key in alternates:
            text = text.replace(f'    alternate!("{key}"),\n', "")
        text = re.sub(r"pub const CHOICES: \[Choice; \d+\]", "pub const CHOICES: [Choice; 3]", text)
        # The macro is unused once no alternate is left.
        text = text.replace("macro_rules! alternate {", "#[allow(unused_macros)]\nmacro_rules! alternate {", 1) \
            if "#[allow(unused_macros)]\nmacro_rules! alternate" not in text else text
        app_icon.write_text(text, encoding="utf-8")
    for key in alternates:
        remove(root, f"assets/app-icons/{key}.png")
    for ftl in (root / "locales").glob("*/settings.ftl"):
        text = ftl.read_text(encoding="utf-8")
        out = re.sub(r"(?m)^settings-app-icon-(?:" + "|".join(map(re.escape, alternates)) + r") = .*\n", "", text)
        if out != text:
            ftl.write_text(out, encoding="utf-8")
    edit(root, "scripts/mcpb.sh", "assets/app-icons/borealis.png",
         "assets/app-icons/hitechcloud-mail-light.png")

    # The menu bar icon, the wordmark and the disk image's background carried upstream's
    # logo and name: the tray icon is HiTechCloud's logo as a template picture, the
    # wordmark is HiTechCloud's logo file itself, and the background loses its text.
    brand = root / "tools" / "rebrand" / "brand"
    try:
        from PIL import Image, ImageDraw
        logo = Image.open(brand / "hitechcloud500.png").convert("RGBA")
        tray = Image.new("RGBA", (48, 36), (0, 0, 0, 0))
        mark = logo.resize((36, 36), Image.LANCZOS)
        alpha = mark.split()[3]
        black = Image.new("RGBA", (36, 36), (0, 0, 0, 255))
        black.putalpha(alpha)
        tray.alpha_composite(black, (6, 0))
        tray.save(root / "assets" / "tray-macos.png", optimize=True)
        for name, scale in (("background.png", 1), ("background@2x.png", 2)):
            p = root / "assets" / "dmg" / name
            if p.exists():
                img = Image.open(p).convert("RGBA")
                # Upstream's caption ("DRAG ... TO APPLICATIONS") sits at the top, over the
                # dark sky: covered with the sky's own colour, sampled beside it.
                box = (140 * scale, 35 * scale, 520 * scale, 72 * scale)
                colour = img.getpixel((120 * scale, 53 * scale))
                ImageDraw.Draw(img).rectangle(box, fill=colour)
                img.save(p, optimize=True)
    except ImportError:
        warn("Pillow missing: assets/tray-macos.png and assets/dmg/background*.png not redone")
    shutil.copyfile(brand / "hitechcloudvn.svg", root / "assets" / "icons" / "wordmark.svg")

    # README screenshots of upstream's window (its name and icon in them).
    for name in ("showcase-light.png", "showcase-dark.png"):
        remove(root, f".github/assets/{name}")
    readme = root / "README.md"
    if readme.exists():
        text = readme.read_text(encoding="utf-8")
        text = re.sub(r"[ \t]*<picture>\s*<source[^>]*showcase-dark\.png[^>]*/>\s*<img[^>]*showcase-light\.png[^>]*/>\s*</picture>\n?", "", text)
        text = re.sub(r"[ \t]*<(?:img|source)\b[^>]*showcase-(?:light|dark)\.png[^>]*>\n?", "", text)
        readme.write_text(text, encoding="utf-8")

    # 4. Upstream's package sources and their signing keys: not ours to ship. The .deb and
    # the .rpm add no source (updates come from the GitHub releases, installed by hand).
    remove(root, "linux/hitechcloud-mail-archive-key.asc")
    remove(root, "linux/hitechcloud-mail-archive-keyring.gpg")
    edit(root, "scripts/bundle-linux.sh",
         r"# HiTechCloud Mail's package source \(.*?\n(?:#.*\n)*install -Dm644 linux/hitechcloud-mail-archive-keyring\.gpg.*\nmkdir -p \"\$root/etc/apt/sources\.list\.d\"\ncat >\"\$root/etc/apt/sources\.list\.d/hitechcloud-mail\.sources\" <<EOF\n(?:.*\n)*?EOF\nchmod 644 \"\$root/etc/apt/sources\.list\.d/hitechcloud-mail\.sources\"\nmkdir -p \"\$root/DEBIAN\"\necho /etc/apt/sources\.list\.d/hitechcloud-mail\.sources >\"\$root/DEBIAN/conffiles\"\n",
         "# No package source is added: HiTechCloud Mail's packages come from its GitHub releases.\nmkdir -p \"$root/DEBIAN\"\n",
         regex=True)
    edit(root, "scripts/bundle-linux.sh",
         r"install -Dm644 linux/hitechcloud-mail-archive-key\.asc .*\nmkdir -p \"\$tree/etc/yum\.repos\.d\" \"\$top\"\ncat >\"\$tree/etc/yum\.repos\.d/hitechcloud-mail\.repo\" <<'EOF'\n(?:.*\n)*?EOF\nchmod 644 \"\$tree/etc/yum\.repos\.d/hitechcloud-mail\.repo\"\n",
         "mkdir -p \"$top\"\n", regex=True)
    edit(root, "scripts/bundle-linux.sh",
         r"# openSUSE: the same source for zypper.*\n(?:#.*\n)*%post\n(?:.*\n)*?%postun\n(?:.*\n)*?fi\n\n",
         "", regex=True)
    edit(root, "scripts/bundle-linux.sh",
         "%config(noreplace) /etc/yum.repos.d/hitechcloud-mail.repo\n/usr/share/hitechcloud-mail/hitechcloud-mail.asc\n", "")

    # 5. The engine: HiTechCloud Mail's core, at its release.
    core_tag = "v0.1.142-hitechcloud.1"
    edit(root, "Cargo.toml", r'(hitechcloud-mail-core = \{ git = "https://github\.com/hitechcloudvn/hitechcloud-mail-desktop-core", tag = )"v[^"]+"',
         rf'\1"{core_tag}"', regex=True)
    rev = None
    try:
        out = subprocess.run(["git", "ls-remote", "https://github.com/hitechcloudvn/hitechcloud-mail-desktop-core",
                              f"refs/tags/{core_tag}^{{}}", f"refs/tags/{core_tag}"],
                             capture_output=True, text=True, timeout=60).stdout.split()
        if out:
            # The peeled commit (^{}) when the tag is annotated, else the tag's own.
            pairs = dict(zip(out[1::2], out[0::2]))
            rev = pairs.get(f"refs/tags/{core_tag}^{{}}") or pairs.get(f"refs/tags/{core_tag}")
    except Exception:
        pass
    if rev:
        edit(root, "Cargo.toml",
             r'(imap-proto = \{ git = "https://github\.com/hitechcloudvn/hitechcloud-mail-desktop-core", rev = )"[0-9a-f]+"',
             rf'\1"{rev}"', regex=True)
    else:
        warn(f"core tag {core_tag} not found: imap-proto's rev in Cargo.toml not updated")

    # 6. Updates: no feed is built in (HITECHCLOUD_MAIL_UPDATE_FEED unset), and upstream's keys
    # are gone, so nothing from upstream can ever pass for an update. HiTechCloud's own
    # keys go here when it signs releases (CHANGES-HITECHCLOUD.md).
    edit(root, "src/update.rs",
         r"const UPDATE_KEY: \[u8; 32\] = \[\n(?:    0x[0-9a-f]{2}(?:, 0x[0-9a-f]{2})*,\n)+\];",
         "const UPDATE_KEY: [u8; 32] = [0; 32]; // HiTechCloud's update key: none yet (see CHANGES-HITECHCLOUD.md)",
         regex=True)
    edit(root, "src/update.rs",
         "    #[test]\n    fn hitechcloudmails_released_signatures_pass_with_its_key_and_altered_ones_do_not() {",
         "    #[test]\n    #[ignore = \"upstream's signed releases: HiTechCloud Mail has no update key of its own yet\"]\n"
         "    fn hitechcloudmails_released_signatures_pass_with_its_key_and_altered_ones_do_not() {")
    for rel in ("src/update.rs", "src/mcp/peer.rs", "SECURITY.md", "docs/releasing.md",
                ".github/workflows/macos.yml"):
        edit(root, rel, "62TSR9B3L6", "HITECHCLOUD_TEAM_ID", optional=True)
    edit(root, "docs/releasing.md", "Developer ID Application: Luan Gjokaj (HITECHCLOUD_TEAM_ID)",
         "Developer ID Application: <HiTechCloud's Apple team> (HITECHCLOUD_TEAM_ID)", optional=True)
    # The update feed in the workflows: not set, so release builds never update themselves.
    for wf in (root / ".github" / "workflows").glob("*.yml"):
        text = wf.read_text(encoding="utf-8")
        out = re.sub(r"(?m)^\s*HITECHCLOUD_MAIL_UPDATE_FEED: .*\n", "", text)
        # No Google or Microsoft client of its own is built in (sign-in to those is to go
        # through HiTechCloud's IAM), and no usage-count key.
        out = re.sub(r"(?m)^\s*HITECHCLOUD_MAIL_(?:BUILTIN_(?:GOOGLE|MICROSOFT)_CLIENT_\w+|POSTHOG_KEY): \$\{\{ secrets\.\w+ \}\}\n", "", out)
        if out != text:
            wf.write_text(out, encoding="utf-8")
    edit(root, "src/update_linux.rs",
         '        let workflow = include_str!("../.github/workflows/linux.yml");\n'
         '        assert!(workflow.contains("feed latest-tarball .tar.gz"));\n'
         '        assert!(!workflow.contains("latest-linux-x86_64.json"));\n',
         '        let workflow = include_str!("../.github/workflows/linux.yml");\n'
         '        assert!(!workflow.contains("latest-linux-x86_64.json"));\n')

    # 7. Code owners: upstream's maintainer is not this repository's reviewer.
    co = root / ".github" / "CODEOWNERS"
    if co.exists():
        co.write_text("# HiTechCloud Mail: no code owners are required.\n", encoding="utf-8")

    # 8. Release workflows (see workflows_desktop below).
    workflows_desktop(root)

    # 9. Upstream's chat (Discord) is not HiTechCloud's channel: its support portal is.
    for md in [root / "README.md", *(root / "docs" / "readme").glob("README*.md")]:
        if not md.exists():
            continue
        text = md.read_text(encoding="utf-8")
        out = text.replace(
            'img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord"',
            'img.shields.io/badge/support-HiTechCloud-0b5cad?style=flat" alt="HiTechCloud Support"')
        out = out.replace('<a href="https://support.hitechcloud.vn">Discord</a>',
                          '<a href="https://support.hitechcloud.vn">HiTechCloud Support</a>')
        out = re.sub(r"\[Discord\w*\]\(https://support\.hitechcloud\.vn\)",
                     "[HiTechCloud Support](https://support.hitechcloud.vn)", out)
        if out != text:
            md.write_text(out, encoding="utf-8")
    edit(root, "windows/installer.iss", "AppPublisher=HiTechCloud Mail",
         "AppPublisher=HiTechCloud (Pho Tue Software Solutions JSC)")
    edit(root, "docs/releasing.md", " (`luangjokaj`)", "", optional=True)

    # 10. Say at the top of the README that this is a modified version of upstream's.
    banner = (
        "<!-- hitechcloud:keep -->\n"
        "> **HiTechCloud Mail** is a modified version of [Nimbra](https://github.com/nimbra-mail/desktop)"
        " by Luan Gjokaj and the Nimbra contributors, rebranded and distributed by"
        " [HiTechCloud](https://hitechcloud.vn) under the same license, the GNU GPL v3.0 or later."
        " See [NOTICE](NOTICE) and [CHANGES-HITECHCLOUD.md](CHANGES-HITECHCLOUD.md)."
        " It is not made or supported by the Nimbra authors.\n"
        "<!-- /hitechcloud:keep -->\n\n"
    )
    if readme.exists():
        text = readme.read_text(encoding="utf-8")
        if "hitechcloud:keep" not in text:
            readme.write_text(banner + text, encoding="utf-8")

    # 12. Tests whose upstream strings the renaming changed in two ways, or which named what
    # is gone (the alternate icons, the release-notes pages on upstream's site).
    test_edits(root)
    vouched(root)

    # 11. NOTICE and CHANGES-HITECHCLOUD.md (kept as they are once there), and the release's
    # notes in CHANGELOG.md, which the release workflow publishes.
    files_dir = Path(__file__).resolve().parent / "files"
    for name in ("NOTICE", "CHANGES-HITECHCLOUD.md"):
        if not (root / name).exists() and (files_dir / name).exists():
            shutil.copyfile(files_dir / name, root / name)
    entry = files_dir / "CHANGELOG-entry.md"
    log = root / "CHANGELOG.md"
    if entry.exists() and log.exists():
        text = log.read_text(encoding="utf-8")
        block = entry.read_text(encoding="utf-8")
        heading = block.splitlines()[1]
        if heading not in text:
            i = text.find("\n## [")
            text = text[: i + 1] + block + "\n" + text[i + 1 :] if i >= 0 else text + "\n" + block
            log.write_text(text, encoding="utf-8")


def workflows_desktop(root: Path):
    """Release jobs for HiTechCloud's tags (vX.Y.Z-hitechcloud.N): unsigned builds attached
    to one GitHub Release, without upstream's package sources, update feeds, signing with
    upstream's identities, Homebrew push or Discord announcement. The jobs that replace
    upstream's are in tools/rebrand/workflows/."""
    wf = root / ".github" / "workflows"
    tails = Path(__file__).resolve().parent / "workflows"
    remove(root, ".github/workflows/announce-release.yml")
    for name, start in (("linux.yml", "  release:\n    name: Wait for the macOS release\n"),
                        ("windows.yml", "  release:\n    name: Wait for the macOS release\n"),
                        ("macos.yml", "  sign:\n    name: Sign, notarize and attest\n")):
        p = wf / name
        tail = (tails / name.replace(".yml", "-publish.yml")).read_text(encoding="utf-8")
        text = p.read_text(encoding="utf-8")
        if tail in text:
            continue
        cut = text.find(start)
        if cut < 0:
            # A rerun: everything from the first HiTechCloud comment on is ours.
            cut = text.find("  # HiTechCloud Mail: ")
        if cut < 0:
            warn(f"{name}: release jobs not found")
            continue
        p.write_text(text[:cut] + tail, encoding="utf-8")
    # The Mac build: a tag may carry a suffix, and without HiTechCloud's sign-in clients the
    # build is not a "release" (which would demand them).
    edit(root, ".github/workflows/macos.yml",
         '[ "v$version" = "$TAG" ] || { echo "::error::Cargo.toml says $version, the tag $TAG"; exit 1; }',
         '[[ "$TAG" == "v$version" || "$TAG" == "v$version-"* ]] || { echo "::error::Cargo.toml says $version, the tag $TAG"; exit 1; }')
    edit(root, ".github/workflows/macos.yml", '          HITECHCLOUD_MAIL_RELEASE: "1"\n', "")
    # One runner for each kind of Mac, at once: after each other they came close to the job's 90 minutes.
    edit(root, ".github/workflows/macos.yml",
         "    name: Build for Apple silicon and Intel\n"
         "    runs-on: macos-26\n"
         "    timeout-minutes: 90\n",
         "    name: Build for ${{ matrix.mac }}\n"
         "    runs-on: macos-26\n"
         "    timeout-minutes: 90\n"
         "    strategy:\n"
         "      matrix:\n"
         "        include:\n"
         "          - mac: Apple silicon\n"
         "            arch: arm64\n"
         "            target: \"\"\n"
         "            bundle: target/bundle\n"
         "          - mac: Intel\n"
         "            arch: x86_64\n"
         "            target: x86_64-apple-darwin\n"
         "            bundle: target/bundle-x86_64-apple-darwin\n")
    edit(root, ".github/workflows/macos.yml",
         "      - name: Build HiTechCloudMail.app (Apple silicon, then Intel)\n"
         "        env:\n"
         "          HITECHCLOUD_MAIL_SKIP_SIGN: \"1\"\n"
         "        run: |\n"
         "          ./scripts/bundle-macos.sh\n"
         "          HITECHCLOUD_MAIL_MAC_TARGET=x86_64-apple-darwin ./scripts/bundle-macos.sh\n"
         "          # A tarball keeps the bundles' permissions and links as they are.\n"
         "          tar -czf apps.tar.gz target/bundle/HiTechCloudMail.app target/bundle-x86_64-apple-darwin/HiTechCloudMail.app\n",
         "      - name: Build HiTechCloudMail.app\n"
         "        env:\n"
         "          HITECHCLOUD_MAIL_SKIP_SIGN: \"1\"\n"
         "          HITECHCLOUD_MAIL_MAC_TARGET: ${{ matrix.target }}\n"
         "          ARCH: ${{ matrix.arch }}\n"
         "          BUNDLE: ${{ matrix.bundle }}\n"
         "        run: |\n"
         "          ./scripts/bundle-macos.sh\n"
         "          # The app is for the Mac it is named after: the two are packed under their own names.\n"
         "          lipo \"$BUNDLE/HiTechCloudMail.app/Contents/MacOS/hitechcloud-mail\" -verify_arch \"$ARCH\"\n"
         "          # A tarball keeps the bundle's permissions and links as they are.\n"
         "          tar -czf \"app-$ARCH.tar.gz\" \"$BUNDLE/HiTechCloudMail.app\"\n")
    edit(root, ".github/workflows/macos.yml",
         "          name: hitechcloud-mail-macos-apps\n"
         "          path: apps.tar.gz\n",
         "          name: hitechcloud-mail-macos-app-${{ matrix.arch }}\n"
         "          path: app-${{ matrix.arch }}.tar.gz\n")
    edit(root, "scripts/bundle-macos.sh",
         '# Release builds update themselves from the website\'s manifest (src/update.rs); others never.\n'
         'if [ "${HITECHCLOUD_MAIL_RELEASE:-}" = "1" ]; then\n'
         '  export HITECHCLOUD_MAIL_UPDATE_FEED="https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases/latest/download/latest.json"\n'
         'fi\n',
         "# No update feed is built in (HiTechCloud Mail publishes none yet): builds never update themselves.\n")


# --------------------------------------------------------------------------------------
# hitechcloud-mail-android (from nimbra-mail/android)

def android(root: Path):
    pass


# --------------------------------------------------------------------------------------
# hitechcloud-mail-ios (from nimbra-mail/ios)

def ios(root: Path):
    pass


# --------------------------------------------------------------------------------------
# homebrew-tap

def tap(root: Path):
    pass


def vouched(root: Path):
    """Upstream's vouch list names its contributors; this repository's is HiTechCloud's.
    The labelling workflow (pull_request_target) does not start in HiTechCloud's org: gone."""
    for rel in (".github/workflows/vouch-label.yml", ".github/vouch/unverified-pr.md",
                ".github/vouch/denounced.md"):
        (root / rel).unlink(missing_ok=True)
    edit(root, ".github/vouch/status.sh",
         "# unvouched. Used by vouch-gate.yml (whose pull requests run CI by themselves) and\n"
         "# vouch-label.yml (whose pull requests are marked unverified), so both read the\n"
         "# list the same way.",
         "# unvouched. Used by vouch-gate.yml (whose pull requests run CI by themselves).",
         optional=True)
    path = root / ".github/VOUCHED.td"
    if path.exists():
        lines = path.read_text(encoding="utf-8").splitlines()
        head = [line for line in lines if line.startswith("#")]
        path.write_text("\n".join(head + ["thanhan92f1"]) + "\n", encoding="utf-8")


def test_edits(root: Path):
    # Upstream's release signature, made with its key, which is not built in.
    edit(root, "src/update_windows.rs",
         "    #[test]\n    fn a_release_signature_checks_with_the_built_in_key() {",
         '    #[test]\n    #[ignore = "upstream\'s signature; HiTechCloud\'s update key is not set yet"]\n'
         "    fn a_release_signature_checks_with_the_built_in_key() {")
    for rel in ("src/main.rs", "src/reader_keys_tests.rs", "src/shortcuts.rs"):
        # GPUI action names: the namespace is the identifier `hitechcloudmail`.
        edit(root, rel, "hitechcloud_mail::", "hitechcloudmail::")
    edit(root, "src/activation.rs", '"gnome-shell/HiTechCloud Mail/2345-0-host_TIME123456"',
         '"gnome-shell/HiTechCloudMail/2345-0-host_TIME123456"')
    for part in ("gmail", "yahoo", "aol"):
        edit(root, "src/add_account.rs",
             f'app_password_help(AppPasswordProvider::{part.capitalize() if part != "gmail" else "Google"}),\n'
             '            "https://support.hitechcloud.vn"',
             f'app_password_help(AppPasswordProvider::{part.capitalize() if part != "gmail" else "Google"}),\n'
             f'            "https://support.hitechcloud.vn#{part}"')
    edit(root, "src/app_icon.rs", 'find("full-moon").map(|c| c.key), Some("full-moon")',
         'find("hitechcloud-mail").map(|c| c.key), Some("hitechcloud-mail")')
    edit(root, "src/logging.rs", 'b"hitechcloud-mail: one\\nhitechcloudmail: tw"',
         'b"hitechcloud-mail: one\\nhitechcloud-mail: tw"')
    edit(root, "src/toast.rs", '"HiTechCloud Mail 0.1.78 is ready."', '"Mailer 0.1.78 is ready."')
    edit(root, "src/webview/mod.rs", '"https://HITECHCLOUD_MAILPAGE.localhost/a"',
         '"https://HITECHCLOUDMAILPAGE.localhost/a"')
    # Release notes: this repository's releases of that version (its tags add "-hitechcloud.N").
    notes = "https://github.com/hitechcloudvn/hitechcloud-mail-desktop/releases?q="
    edit(root, "src/update.rs", 'const RELEASE_NOTES: &str = "https://hitechcloud.vn/";',
         f'const RELEASE_NOTES: &str = "{notes}";')
    edit(root, "src/update.rs", 'assert_eq!(release_notes("0.1.3"), "https://hitechcloud.vn/");',
         f'assert_eq!(release_notes("0.1.3"), "{notes}0.1.3");')
    edit(root, "src/update.rs", 'assert_eq!(release_notes("v0.1.3"), "https://hitechcloud.vn/");',
         f'assert_eq!(release_notes("v0.1.3"), "{notes}0.1.3");')
