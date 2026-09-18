#!/usr/bin/env python3
"""Package an unchanged rendered report as a smaller, self-contained HTML file."""
import argparse
import base64
import gzip
from html import escape
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--title", default="GlassDB semantic report")
    args = parser.parse_args()
    data = base64.b64encode(gzip.compress(args.input.read_bytes(), mtime=0)).decode("ascii")
    args.output.write_text(f'''<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{escape(args.title)}</title>
<body style="font:16px/1.6 system-ui,sans-serif;padding:24px;color:#20343b;background:#f4f6f5">
<p id="loading">Opening the prepared {escape(args.title)}…</p>
<noscript>This report requires JavaScript. The README also describes how to render an uncompressed copy.</noscript>
<script>
(async () => {{
  try {{
    const bytes = Uint8Array.from(atob('{data}'), value => value.charCodeAt(0));
    const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'));
    const report = await new Response(stream).text();
    document.open(); document.write(report); document.close();
  }} catch (error) {{
    document.getElementById('loading').textContent = 'Could not unpack this report: ' + error.message + '. See README.md for an uncompressed copy.';
  }}
}})();
</script></body></html>
''')


if __name__ == "__main__":
    main()
