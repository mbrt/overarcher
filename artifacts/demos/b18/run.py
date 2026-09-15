#!/usr/bin/env python3
"""Start the real served report and update its local review landing page."""
import argparse
from html import escape
import json
from pathlib import Path
import re
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]


def landing(url):
    brief = json.loads((HERE / 'brief.json').read_text())
    steps = ''.join(f'<li>{escape(step)}</li>' for step in brief['steps'])
    page = f'''<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Overarcher · Open source with its project</title>
<style>
:root {{ font: 16px/1.6 system-ui,sans-serif; color: #20343b; background: #f4f6f5; }}
* {{ box-sizing: border-box; }} body {{ margin: 0; padding: 28px 18px; }}
main {{ max-width: 850px; margin: auto; background: white; border: 1px solid #d7e0dc; border-radius: 10px; padding: 28px; }}
h1 {{ font-size: 26px; line-height: 1.25; margin: 0 0 16px; }} h2 {{ font-size: 18px; }}
p {{ margin: 12px 0; }} li {{ margin: 10px 0; }} .badge {{ color: #21685b; background: #e5f2ee; padding: 3px 8px; border-radius: 4px; }}
a {{ color: #075f54; overflow-wrap: anywhere; }} .launch {{ display: inline-block; background: #137d73; color: white; padding: 10px 18px; border-radius: 6px; text-decoration: none; }}
a:focus-visible {{ outline: 3px solid #137d73; outline-offset: 3px; }}
.flow {{ display: flex; flex-wrap: wrap; align-items: center; gap: 10px; padding: 14px; background: #e5f2ee; border-radius: 6px; }}
.flow span {{ padding: 6px; }} .feedback {{ border-top: 1px solid #d7e0dc; margin-top: 22px; padding-top: 12px; }}
small {{ color: #61736e; }} @media(max-width:600px) {{ body {{ padding: 12px; }} main {{ padding: 18px; }} }}
</style>
<main>
<p><span class="badge">Live feature review · B18</span></p>
<h1>{escape(brief['title'])}</h1>
<p>{escape(brief['changed'])}</p>
<p><strong>Before:</strong> {escape(brief['before'])}</p>
<p><strong>Now:</strong> {escape(brief['after'])}</p>
<div class="flow" aria-label="Source click to local process to editor project and line"><span>Click a source location</span><b aria-hidden="true">→</b><span>Local Overarcher</span><b aria-hidden="true">→</b><span>Project + file + line</span></div>
<p><a class="launch" href="{escape(url, quote=True)}" target="_blank" rel="noopener">Open the live report ↗</a></p>
<small>The report runs locally. Keep the demo command running. If it has stopped, follow the restart instructions in <a href="README.md">README.md</a>; restarting updates this link.</small>
<h2>Try this</h2><ol>{steps}</ol>
<p class="feedback"><strong>Feedback wanted:</strong> {escape(brief['feedback'])} Reply in the conversation.</p>
<p><small>This is a real served report. Automated checks use substitute editor commands to verify arguments; your review confirms the native editor project and cursor behavior. Analysis happens once at startup.</small></p>
</main></html>
'''
    (HERE / 'index.html').write_text(page)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', required=True, type=Path)
    parser.add_argument('--project', type=Path, default=ROOT / 'docs/examples/explorer/fixture')
    args = parser.parse_args()
    command = [str(args.binary.resolve()), str(args.project.resolve()), '--level', 'dep_demo:lib:dep_demo', '--focus', 'search', '--context', 'both', '--serve']
    process = subprocess.Popen(command, cwd=ROOT, stdout=subprocess.PIPE, text=True, bufsize=1)
    try:
        for line in process.stdout:
            print(line, end='', flush=True)
            match = re.search(r'http://127\.0\.0\.1:\d+/[^\s]*', line)
            if match:
                landing(match.group())
                print(f'Review page: {HERE / "index.html"}', flush=True)
                break
        else:
            raise SystemExit('The report stopped before printing its local URL.')
        for line in process.stdout:
            print(line, end='', flush=True)
        raise SystemExit(process.wait())
    except KeyboardInterrupt:
        pass
    finally:
        if process.poll() is None:
            process.terminate()
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()


if __name__ == '__main__':
    main()
