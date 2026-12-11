#!/usr/bin/env bash
# Build the user guide: website, LaTeX sources and PDF.
#   bash docs/build.sh          everything
#   bash docs/build.sh site     website only
#   bash docs/build.sh pdf      LaTeX and PDF only
set -euo pipefail
cd "$(dirname "$0")"
what="${1:-all}"
out=_build

if [[ "$what" == all || "$what" == site ]]; then
  python3 -m sphinx -b html -W --keep-going -j auto . "$out/html"
  touch "$out/html/.nojekyll"
fi

if [[ "$what" == all || "$what" == pdf ]]; then
  python3 -m sphinx -b latex -j auto . "$out/latex"
  # latexmk handles the repeated XeLaTeX runs, the index and the bibliography.
  # The bibliography is rendered by sphinxcontrib-bibtex, so latexmk must not run bibtex itself.
  if ! make -C "$out/latex" LATEXMKOPTS="-interaction=nonstopmode -halt-on-error -bibtex-" >"$out/latex/make.out" 2>&1; then
    echo "latexmk failed; tail of make output and log:" >&2
    tail -40 "$out/latex/make.out" >&2
    tail -60 "$out/latex/acd-user-guide.log" >&2 || true
    exit 1
  fi
  mkdir -p "$out/pdf"
  cp "$out/latex/acd-user-guide.pdf" "$out/pdf/"
  # LaTeX sources as a zip (sources, figures, fonts, style files; no build products).
  rm -f "$out/pdf/acd-user-guide-latex.zip"
  (cd "$out/latex" && zip -qr "../pdf/acd-user-guide-latex.zip" . -x '*.aux' '*.log' '*.out' '*.toc' '*.fls' '*.fdb_latexmk' '*.idx' '*.ind' '*.ilg' '*.xdv' '*.pdf' '*.bbl' '*.blg')
  # Publish both next to the website so the Downloads page can link them.
  if [[ -d "$out/html" ]]; then
    mkdir -p "$out/html/downloads"
    cp "$out/pdf/"* "$out/html/downloads/"
  fi
  echo "PDF: docs/$out/pdf/acd-user-guide.pdf"
fi
