"""Turn a command's coloured output into an SVG: screenshot.py OUT.svg COMMAND..."""
import html, os, re, subprocess, sys

COLOURS = {"31": "#ff7b72", "32": "#7ee787", "33": "#e3b341", "34": "#79c0ff"}
SIZE, LEAD, CHAR, PAD = 14, 21, 8.43, 28

out, command = sys.argv[1], sys.argv[2:]
env = {**os.environ, "CLICOLOR_FORCE": "1"}
text = subprocess.run(command, capture_output=True, text=True, env=env).stdout.rstrip("\n")
prompt = "\x1b[2m$\x1b[0m ltx " + " ".join(command[1:]).replace("examples/", "")
rows, y = [], PAD + SIZE
for line in [prompt, ""] + text.split("\n"):
    x, style, spans = 0, "", []
    for part in re.split(r"(\x1b\[[\d;]*m)", line):
        if part.startswith("\x1b"):
            codes = part[2:-1].split(";")
            style = "" if codes == ["0"] else "".join(
                ' font-weight="600"' if c == "1" else ' opacity=".5"' if c == "2" else f' fill="{COLOURS[c]}"'
                for c in codes)
        elif part:
            # Pin every run to the grid, whatever font the reader has.
            spans.append(f'<tspan x="{PAD + x * CHAR:.1f}" textLength="{len(part) * CHAR:.1f}"{style}>{html.escape(part).replace(" ", "&#160;")}</tspan>')
            x += len(part)
    rows.append(f'<text y="{y}">{"".join(spans)}</text>')
    y += LEAD
width = 2 * PAD + CHAR * max(len(re.sub(r"\x1b\[[\d;]*m", "", l)) for l in text.split("\n"))
open(out, "w").write(
    f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width:.0f} {y + PAD - LEAD:.0f}" fill="#e6edf3" '
    f'font-family="ui-monospace,SFMono-Regular,Menlo,Consolas,monospace" font-size="{SIZE}" xml:space="preserve">'
    f'<rect width="100%" height="100%" rx="10" fill="#0d1117"/>{"".join(rows)}</svg>\n')
