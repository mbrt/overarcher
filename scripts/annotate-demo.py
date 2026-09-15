#!/usr/bin/env python3
"""Put a review brief at the top of a generated Overarcher demo."""

import argparse
from html import escape
import json
from pathlib import Path
import tempfile

START = "<!-- OVERARCHER_REVIEW_START -->"
END = "<!-- OVERARCHER_REVIEW_END -->"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("demo", type=Path, help="generated HTML file to annotate in place")
    parser.add_argument("brief", type=Path, help="JSON review brief")
    args = parser.parse_args()
    brief = json.loads(args.brief.read_text(encoding="utf-8"))
    for key in ("title", "changed", "before", "after", "feedback"):
        if not isinstance(brief.get(key), str) or not brief[key].strip():
            parser.error(f"brief needs nonempty text for {key}")
    if not isinstance(brief.get("steps"), list) or not brief["steps"] or any(
        not isinstance(step, str) or not step.strip() for step in brief["steps"]
    ):
        parser.error("brief needs a nonempty list of text steps")
    document = args.demo.read_text(encoding="utf-8")
    prefix, body_tag, body = document.partition("<body>")
    if not body_tag or '<script id="snapshot" type="application/json">' not in body:
        parser.error("demo must be generated Overarcher HTML")
    body = body.lstrip("\n")
    if body.startswith(START):
        _, end_tag, body = body.partition(END)
        if not end_tag:
            parser.error("existing review block is incomplete")
        body = body.lstrip("\n")
    fields = {key: escape(value) for key, value in brief.items() if isinstance(value, str)}
    steps = "".join(f"<li>{escape(step)}</li>" for step in brief["steps"])
    block = f"""{START}
<style>
#prototype-review {{ background: #e5f2ee; border-bottom: 2px solid #137d73; padding: 18px 24px; color: #20343b; }}
#prototype-review .review-content {{ max-width: 1100px; margin: 0 auto; }}
#prototype-review h2 {{ font-size: 20px; margin: 0 0 8px; }}
#prototype-review p {{ margin: 6px 0; }}
#prototype-review ol {{ margin: 4px 0 8px; padding-left: 22px; }}
#prototype-review li {{ margin: 3px 0; }}
#prototype-review a {{ color: #075f54; }}
#prototype-review .review-feedback {{ border-top: 1px solid #a8bdb4; padding-top: 8px; }}
@media (max-width: 850px) {{ #prototype-review {{ padding: 14px; }} }}
</style>
<section id="prototype-review" aria-labelledby="prototype-review-title">
  <div class="review-content">
    <h2 id="prototype-review-title">{fields['title']}</h2>
    <p><strong>What changed:</strong> {fields['changed']}</p>
    <p><strong>Before:</strong> {fields['before']} <strong>Now:</strong> {fields['after']}</p>
    <p><strong>Try this:</strong></p>
    <ol>{steps}</ol>
    <p class="review-feedback"><strong>Feedback wanted:</strong> {fields['feedback']} Reply in the conversation.</p>
    <p><a href="#graph" onclick="document.getElementById('graph').scrollIntoView(); return false">Go to the live diagram ↓</a></p>
  </div>
</section>
{END}
"""
    # Replace the page only after the whole brief is validated and rendered.
    with tempfile.NamedTemporaryFile(mode="w", encoding="utf-8", dir=args.demo.parent, delete=False) as output:
        temporary = Path(output.name)
        try:
            output.write(prefix + body_tag + "\n" + block + body)
            output.flush()
            temporary.chmod(args.demo.stat().st_mode & 0o777)
            temporary.replace(args.demo)
        finally:
            temporary.unlink(missing_ok=True)
    print(f"Updated review introduction: {args.demo}")


if __name__ == "__main__":
    main()
