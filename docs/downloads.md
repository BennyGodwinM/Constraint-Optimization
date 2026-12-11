# Downloads

This guide is also available as a PDF and as LaTeX source, built from the same pages as the website.

| Format | File |
|---|---|
| PDF (A4, about 130 pages, with all figures and the bibliography) | [acd-user-guide.pdf](https://bennygodwinm.github.io/Constraint-Optimization/downloads/acd-user-guide.pdf) |
| LaTeX sources (XeLaTeX; includes figures, fonts and style files) | [acd-user-guide-latex.zip](https://bennygodwinm.github.io/Constraint-Optimization/downloads/acd-user-guide-latex.zip) |

Release builds attach the PDF to each [GitHub release](https://github.com/BennyGodwinM/Constraint-Optimization/releases),
so a PDF always matches the version it documents.

To rebuild the LaTeX source yourself: `sphinx-build -b latex docs docs/_build/latex`, then `make -C docs/_build/latex`
(needs XeLaTeX, `latexmk` and the TeX Gyre fonts). See [Building the guide](development/building-the-docs.md).
