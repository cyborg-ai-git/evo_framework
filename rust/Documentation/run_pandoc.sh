#!/bin/bash
clear
#sudo apt install -y pandoc texlive-latex-base texlive-xetex librsvg2-bin

# Create dark.tex template (QUOTED HEREDOC TO PREVENT $body$ EXPANSION)

# Create dark.tex template (QUOTED HEREDOC TO PREVENT $body$ EXPANSION)
cat << 'EOF' > dark_old.tex
\documentclass{article}
\usepackage{xcolor}
\pagecolor{black}
\color{white}
\usepackage{hyperref}
\usepackage{tocloft} % Add this for TOC control
\hypersetup{colorlinks=true, linkcolor=orange, urlcolor=orange}
\usepackage{fancyvrb}
\usepackage{framed}
\usepackage{graphicx}
\usepackage{fontspec}
\setkeys{Gin}{width=\textwidth,height=\textheight,keepaspectratio}
\setmainfont{Arial}
% Define code block environments
\newenvironment{Shaded}{%
  \def\FrameCommand##1{\fboxsep=\FrameSep\colorbox{shadecolor}{##1}}%
  \MakeFramed{\advance\hsize-\width \FrameRestore}}%
{\endMakeFramed}

\newenvironment{Highlighting}{\begin{Shaded}}{\end{Shaded}}

% Define tight list spacing
\providecommand{\tightlist}{%
  \setlength{\itemsep}{0pt}\setlength{\parskip}{0pt}}

% Set code block background
\definecolor{shadecolor}{gray}{0.1}

% TOC styling
\renewcommand{\contentsname}{\large\textbf{Contents}}
\setlength{\cftbeforesecskip}{4pt} % Now works with tocloft

\begin{document}

% Title page with logo and title
\begin{titlepage}
 \begin{center}

    \includegraphics[width=0.9\textwidth]{./data/logo_evo.png}

    % Add title section
    \title{$title$}
    \author{$author$}
    \date{$date$}

      \end{center}
      \vspace*{\fill}
\end{titlepage}
 \maketitle
% Abstract on a new page
\newpage
\begin{abstract}
    This is the abstract of your document. It now appears on a separate page.
\end{abstract}

\newpage
{
\hypersetup{linkcolor=white}
\tableofcontents
}

\newpage
$body$
\end{document}

EOF

# Create intro.md
cat << EOF > intro.md
---
title: "My Document"
author: "Your Name"
date: "2023-10-20"
---

# Introduction

This is the **introduction** to the document. Here you can:

- Explain the purpose of the document
- Define key concepts
- Provide an overview of the content
EOF

# Create appendix.md
cat << EOF > appendix.md
# Appendix

## Additional Resources
- [Pandoc Documentation](https://pandoc.org)
- [Markdown Guide](https://www.markdownguide.org)

## References
1. Reference 1
2. Reference 2

## FAQ
**Q:** What is this document about?
**A:** This document covers...
EOF

pandoc intro.md *.md appendix.md \
  -o output11.pdf \
  --pdf-engine=xelatex \
  --template=dark.tex \
  --metadata logo="./data/evo_framework.png" \
  --metadata title="Evo Framework" \
  --metadata subtitle="Developer Guide" \
  --metadata author="Massimiliano Pizzola" \
  --metadata version="v2025311" \
  --no-highlight \
  --number-sections \
  --toc
open output11.pdf

# Run pandoc with the template

#pandoc intro.md *.md appendix.md --template=dark.tex --toc --no-highlight -o output2.pdf


#pandoc intro.md *.md appendix.md --toc --pdf-engine=xelatex  -o output_white.pdf
#pandoc README.md -s -o evo_framework.pdf
#pandoc README.md -f markdown -t html -s -o evo_framework.html
#pandoc evo_framework.html -f html -t odt -o evo_framework.odt
