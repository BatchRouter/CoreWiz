# Wiz presentation audit

## Pass 1 · Public baseline

Captured at 02:47 UTC on December 13, 2026. All seven public project homes, the CopyWiz research page and seven nested ZipWiz research pages returned HTTP 200. Chromium rendered all 15 routes at 1440, 390 and 320 CSS pixels. Seven repository roots rendered the default-branch README in GitHub, and its six existing image URLs decoded successfully.

| Check | Baseline |
| --- | --- |
| Page titles, descriptions and canonical links | 15 titles, 10 descriptions and 9 canonicals. StartWiz lacked a canonical URL. The five ZipWiz Lab pages lacked descriptions and canonicals. |
| Social and structured data | 6 Open Graph titles and descriptions, 4 Open Graph images, 3 X card types and 4 pages with JSON-LD. CopyWiz research, both ZipWiz research summaries and all five Lab pages lacked social metadata. |
| Sitemaps | 3 reachable files for SpaceWiz, SearchWiz and ZipWiz. CoreWiz, StartWiz, CopyWiz and McpWiz returned 404 for their sitemap endpoints. The five Lab pages were absent from the existing ZipWiz sitemap. |
| Mobile navigation and keyboard | All pages fit at 320px. SpaceWiz, SearchWiz and CopyWiz hid local section links on mobile. Two Lab pages omitted a skip link, and all five Lab pages put the research overview first in Tab order. |
| Type and visual hierarchy | At 390px, body text varied from 16 to 17px with 23.2 to 28.05px line height. H1 size varied from 32 to 60px and its weights were 650, 680 and 700. Header and footer links varied by product and depth. |
| GitHub README | All seven had the prescribed H2 sequence. SpaceWiz and SearchWiz had descriptive visuals, CopyWiz had a logo, and four had text-only introductions. All repository homepages were already set to their corresponding Pages URL. ZipWiz had no GitHub topics. |

## Pass 2 · Shared design and product examples

The seven product sites now use the same keyboard-accessible header and project footer. All 15 routes load the vendored Inter font and use 16px body text with a 25.6px line height and H1 weight 680 at the browser's default text size. The masthead keeps all page actions visible at phone widths, and the footer links to each of the seven project sites.

The seven staged READMEs retain the prescribed H2 sequence. Each leads with its product's purpose and an example graphic. The SpaceWiz treemap and SearchWiz filename search use sample data. CopyWiz illustrates an actual verified copy, ZipWiz shows the running Windows application, and McpWiz shows a read-only tool result. StartWiz demonstrates installer verification, and CoreWiz explains the workspace structure. The seven staged README renders decoded all ten referenced images.

## Pass 3 · Search and sharing

The staged sites expose 15 distinct page titles and descriptions, exact canonical and Open Graph URLs, Open Graph and X previews with accessible descriptions, and schema.org JSON-LD. All seven preview images decoded at 1200×630. Seven sitemap files cover all 15 routes, including the CopyWiz report and all five ZipWiz Lab displays. Five separate ZipWiz HTML receipts retain the original hashed content, and the owning repository's checker verified the full 185-file research manifest and all five rendered displays.

## Pass 4 · Browser verification and fixes

Chromium 159.0.8154.58 passed all 45 page layouts at 1440, 390 and 320 CSS pixels. Each page had a visible first-Tab skip link that focused the main content on activation. No page overflowed horizontally, and common navigation honored reduced-motion preferences. The staged review found a two-pixel overflow on SpaceWiz, which was fixed by bringing the hero glow within the page gutters. Thirty automated WCAG 2.1 AA scans at 1440 and 390px reported zero violations. Desktop and phone screenshots also confirmed StartWiz's warm gold accent across the site, README illustration and social preview.

Sixteen interaction checks passed at 1440 and 320px. They selected installer platforms with the keyboard, opened the Linux install command and identified five checksum manifests in StartWiz, drilled into SpaceWiz's sample drive, searched the SearchWiz sample index, downloaded and parsed 18 CopyWiz CSV rows, and exercised ZipWiz's release details, software filters, scoring presets, search and direct program links.

## Reproduce the rendered checks

```sh
python -m pip install playwright cmarkgfm
python -m playwright install chromium
python scripts/check-presentation.py --worktrees .. --report staged.json
python scripts/check-presentation.py --report live.json
```

The staged command expects the seven repositories as siblings and Node.js on `PATH`. It builds the StartWiz catalog in a temporary directory, renders GitHub-flavored Markdown and serves local assets under the real Pages URL paths through Chromium. The live command opens the deployed pages and the rendered default-branch READMEs on GitHub anonymously and checks the published ZipWiz Lab receipt hashes. Both expose errors and a nonzero exit status for a failed check. Use `--axe /path/to/axe.min.js` for automated WCAG 2.1 AA scans and `--screenshots /path/to/output` for actual 1440px and 390px screenshots.
