"""Render the CopyWiz technical report from the adjacent historical CSV.

Install ReportLab, then run python make_pdf.py. No network access is needed.
"""

import csv
from pathlib import Path

from reportlab.lib.colors import HexColor
from reportlab.lib.enums import TA_LEFT
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle
from reportlab.pdfgen.canvas import Canvas
from reportlab.platypus import Paragraph

FOLDER = Path(__file__).resolve().parent
PIN = "d0ca210db76ccf10659d1c9aaf33a5dd304bbfd6"
PRODUCT = f"https://github.com/BatchRouter/CopyWiz/blob/{PIN}/"
FALCON = "https://doi.org/10.1109/TPDS.2023.3282872"
MARLIN = "https://doi.org/10.1145/3577193.3593722"
INK = "#211c15"
SECONDARY = "#554c3e"
RULE = "#ded4c4"
AMBER = "#8c4c0f"
PALE = "#f7efe0"
PAPER = "#fffdf9"
PAGE_W, PAGE_H = A4
MARGIN = 46
WIDTH = PAGE_W - 2 * MARGIN


def linked(label, url):
    return f'<link href="{url}" color="{AMBER}"><u>{label}</u></link>'


def para(canvas, text, y, *, x=MARGIN, width=WIDTH, size=10.4, leading=15, color=INK):
    style = ParagraphStyle("Report", fontName="Helvetica", fontSize=size, leading=leading,
                           textColor=HexColor(color), alignment=TA_LEFT)
    paragraph = Paragraph(text, style)
    _, height = paragraph.wrap(width, PAGE_H)
    paragraph.drawOn(canvas, x, y - height)
    return y - height


def label(canvas, text, x, y, *, size=10, color=INK, bold=False, right=False):
    canvas.setFillColor(HexColor(color))
    canvas.setFont("Helvetica-Bold" if bold else "Helvetica", size)
    (canvas.drawRightString if right else canvas.drawString)(x, y, text)


def fill(canvas, x, y, width, height, color):
    canvas.setFillColor(HexColor(color))
    canvas.rect(x, y, width, height, stroke=0, fill=1)


def line(canvas, x1, y1, x2, y2, color=RULE):
    canvas.setStrokeColor(HexColor(color))
    canvas.setLineWidth(0.7)
    canvas.line(x1, y1, x2, y2)


def frame(canvas, page):
    fill(canvas, 0, 0, PAGE_W, PAGE_H, PAPER)
    fill(canvas, MARGIN, PAGE_H - 55, 24, 3, AMBER)
    label(canvas, "COPYWIZ  /  PROJECT TECHNICAL REPORT", MARGIN + 34, PAGE_H - 55,
          size=8.5, color=AMBER, bold=True)
    label(canvas, "DECEMBER 2026", PAGE_W - MARGIN, PAGE_H - 55,
          size=8.5, color=SECONDARY, right=True)
    line(canvas, MARGIN, 43, PAGE_W - MARGIN, 43)
    label(canvas, "BatchRouter  /  CopyWiz research", MARGIN, 26, size=8.5, color=SECONDARY)
    label(canvas, f"{page} / 2", PAGE_W - MARGIN, 26, size=8.5, color=SECONDARY, right=True)


def observations():
    with (FOLDER / "windows-baseline.csv").open(encoding="utf-8-sig", newline="") as records:
        rows = list(csv.DictReader(records))
    assert len(rows) == 18 and all(row["rounds"] == "3" and row["source_cache"] == "cold" for row in rows)
    index = {(r["workload"], r["route"], r["tool"], r["profile"], r["metric"]): r for r in rows}
    assert len(index) == len(rows)
    return index


def results_table(canvas, rows, y):
    workloads = (("movie", "SSD to SSD", "3.65 GB movie"),
                 ("node", "SSD to SSD", "18,573-file project"),
                 ("node", "SSD to HDD", "18,573-file project"))
    tools = (("CopyWiz", "auto", "CopyWiz auto"), ("robocopy", "MT:8", "robocopy /MT:8"),
             ("robocopy", "single", "robocopy, one thread"), ("robocopy", "MT:32", "robocopy /MT:32"),
             ("Python shutil", "copytree", "Python shutil.copytree"), ("xcopy", "default", "xcopy"),
             ("CopyWiz v0.1", "auto", "CopyWiz v0.1 auto"))
    fill(canvas, MARGIN, y - 38, WIDTH, 38, PALE)
    label(canvas, "Tool / settings", MARGIN + 11, y - 24, size=9.6, bold=True)
    for i, (_, route, workload) in enumerate(workloads):
        x = MARGIN + (266, 386, WIDTH - 10)[i]
        label(canvas, workload, x, y - 15, size=9.2, bold=True, right=True)
        label(canvas, route, x, y - 29, size=8.5, color=SECONDARY, right=True)
    y -= 38
    for n, (tool, profile, name) in enumerate(tools):
        if n == 0:
            fill(canvas, MARGIN, y - 24, WIDTH, 24, "#fbf2df")
        label(canvas, name, MARGIN + 11, y - 15, size=9.5, bold=n == 0)
        for i, (workload, route, _) in enumerate(workloads):
            record = rows.get((workload, route, tool, profile, "process_exit"))
            incomplete = record and record["output_status"] == "incomplete"
            if incomplete:
                assert record["missing_files"] == "961"
            value = record["median_seconds"] + ("*" if incomplete else "") if record else "-"
            x = MARGIN + (266, 386, WIDTH - 10)[i]
            label(canvas, value, x, y - 15, right=True, size=9.6,
                  color=AMBER if n == 0 or incomplete else INK, bold=n == 0)
        y -= 24
        line(canvas, MARGIN, y, PAGE_W - MARGIN, y)
    return y


def page_one(canvas, rows):
    frame(canvas, 1)
    label(canvas, "CopyWiz file copy study", MARGIN, 741, size=33, bold=True)
    y = para(canvas, "Historical Windows measurements for local file copies", 724,
             size=13.2, leading=17, color=SECONDARY)
    y = para(canvas, "CopyWiz and robocopy were within 0.01 s on one large SSD copy. The same "
             "project tree favored robocopy on SSD and CopyWiz when the destination was an HDD.",
             y - 13, size=11.2, leading=16)
    y = para(canvas, "<b>Test host</b> Windows 11, Ryzen 5 3600, 32 GB RAM, NVMe SSD and Seagate SATA HDD. "
             "Defender real-time protection was enabled. The project input was a pnpm tree with 2,363 "
             "directories and about 0.45 GB of content. The movie was a single x264 file.",
             y - 16, size=9.6, leading=14, color=SECONDARY)
    label(canvas, "Median seconds to process exit", MARGIN, y - 30, size=15, bold=True)
    y = para(canvas, "Three rounds per published comparison with cold-source-cache preparation.",
             y - 38, size=9.1, leading=13, color=SECONDARY)
    y = results_table(canvas, rows, y - 10)
    y = para(canvas, "* Each marked xcopy result missed 961 files and is excluded from speed comparisons. "
             "A dash marks a value absent from the published baseline.", y - 9,
             size=8.8, leading=12.8, color=SECONDARY)
    label(canvas, "The storage route changed the result", MARGIN, y - 25, size=14, bold=True)
    y = para(canvas, "For the project, CopyWiz auto took <b>28.44 s</b> on SSD to HDD versus "
             "<b>42.19 s</b> for robocopy /MT:8. On SSD to SSD, robocopy /MT:8 took <b>2.89 s</b> "
             "versus <b>3.55 s</b>. The movie results of <b>1.93 s</b> and <b>1.94 s</b> are too close to "
             "establish a reliable ordering from the published medians. A separate HDD movie test ranged "
             "from 16 to 235 s across tools and rounds and supplies no stable ranking.", y - 33)
    y = para(canvas, linked("Pinned 18-row baseline CSV", PRODUCT + "site/results/windows-baseline.csv")
             + "   &nbsp;·&nbsp;   " + linked("Historical findings", PRODUCT + "FINDINGS.md"),
             y - 18, size=9.2, leading=13)
    assert y > 58, y


def flush_plot(canvas, rows, y):
    chart_x, chart_w = MARGIN + 151, WIDTH - 196
    for tick in range(0, 81, 20):
        x = chart_x + chart_w * tick / 80
        line(canvas, x, y - 101, x, y + 3)
        label(canvas, str(tick), x + 4, y - 113, size=8.2, color=SECONDARY, right=True)
    for i, (tool, profile) in enumerate((("CopyWiz", "auto"), ("robocopy", "MT:8"))):
        for j, (metric, caption, fill_color) in enumerate((("process_exit", "Process exit", AMBER),
                ("exit_plus_sampled_flush", "Exit + sampled flush", "#cbb088"))):
            value = rows[("node", "SSD to HDD", tool, profile, metric)]["median_seconds"]
            row_y = y - 19 - i * 48 - j * 20
            if j == 0:
                label(canvas, f"{tool} {'/MT:8' if tool == 'robocopy' else 'auto'}",
                      MARGIN, row_y + 7, size=9.7, bold=True)
            label(canvas, caption, chart_x - 8, row_y - 4, size=8.8, color=SECONDARY, right=True)
            end = chart_x + chart_w * float(value) / 80
            fill(canvas, chart_x, row_y - 6, end - chart_x, 10, fill_color)
            label(canvas, f"{value} s", end + 6, row_y - 4, size=9, bold=True)
    return y - 119


def page_two(canvas, rows):
    frame(canvas, 2)
    label(canvas, "Where the timer stopped", MARGIN, 741, size=28, bold=True)
    y = para(canvas, "The HDD project test recorded both execution time and a separate sampled "
             "flush. Each bar starts at zero and represents its own reported median.", 724,
             size=11.1, leading=15.5)
    y = flush_plot(canvas, rows, y - 15)
    y = para(canvas, "<b>What the flush covers.</b> After the copy process exited, the harness tried "
             "to flush destination files of at least 1&nbsp;MiB. Smaller files were outside this sample. "
             "The sampled interval does not establish full destination durability.", y - 11)
    label(canvas, "How to reproduce the method", MARGIN, y - 30, size=15, bold=True)
    y = para(canvas, "Use a fresh destination for each run. Prepare a cold source cache with the "
             "harness, record the machine and storage route, and vary tool order with a recorded seed. "
             "Measure process exit and sampled flush separately. Verify expected paths, sizes and "
             "SHA-256 hashes after timing. Report metadata checks separately.", y - 38)
    y = para(canvas, "The original fixtures and per-run SQLite databases are absent from the public "
             "repository. The CSV preserves published medians. The guide uses generated fixtures with "
             "similar shapes. The published baseline covers Windows.",
             y - 10, size=9.5, leading=13.5, color=SECONDARY)
    label(canvas, "Related network research", MARGIN, y - 28, size=15, bold=True)
    y = para(canvas, "<b>Falcon</b> (Arifuzzaman et al., IEEE TPDS, 2023) tuned parallelism online "
             "and considered fairness among transfers on research networks. " +
             linked("10.1109/TPDS.2023.3282872", FALCON), y - 36, size=9.7, leading=14)
    y = para(canvas, "<b>Marlin</b> (Arifuzzaman and Arslan, ACM ICS, 2023) adjusted reading, network "
             "transfer and writing concurrency separately. " + linked("10.1145/3577193.3593722", MARLIN),
             y - 7, size=9.7, leading=14)
    y = para(canvas, "Those publications motivate tests of concurrency and bottlenecks. The CopyWiz "
             "timings are local-copy results from a BatchRouter project report without independent peer review.",
             y - 7, size=9.5, leading=13.5, color=SECONDARY)
    y = para(canvas, linked("Pinned harness", PRODUCT + "bench/bench.py") + "   &nbsp;·&nbsp;   "
             + linked("Reproduction guide", "https://batchrouter.github.io/CopyWiz/research.html#reproduce"),
             y - 16, size=9.2, leading=13)
    assert y > 58, y


def main():
    rows = observations()
    document = Canvas(str(FOLDER / "copywiz-file-copy-study.pdf"), pagesize=A4, invariant=1)
    document.setTitle("CopyWiz file copy study")
    document.setAuthor("BatchRouter")
    document.setCreator("BatchRouter CopyWiz research")
    document.setDateFormatter(lambda *_: "D:20261213000000+00'00'")
    document.setSubject("Historical Windows local file copy measurements and related network research")
    page_one(document, rows)
    document.showPage()
    page_two(document, rows)
    document.showPage()
    document.save()


if __name__ == "__main__":
    main()
