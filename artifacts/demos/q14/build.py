#!/usr/bin/env python3
"""Generate the placement comparison from the committed runnable B02 demo."""

from pathlib import Path
import subprocess
import sys

here = Path(__file__).resolve().parent
root = here.parents[2]
page = (here.parent / 'b02' / 'index.html').read_text()
page = page.replace('</head>', '<style>\n' + (here / 'placements.css').read_text() + '</style>\n</head>')
page = page.replace('</body>', '<script>\n' + (here / 'placements.js').read_text() + '</script>\n</body>')
output = here / 'index.html'
output.write_text(page)
subprocess.run([sys.executable, str(root / 'scripts/annotate-demo.py'), str(output), str(here / 'brief.json')], check=True)
