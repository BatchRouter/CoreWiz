"""Audit the public Wiz sites, or sibling worktrees with --worktrees.

Install Playwright and cmarkgfm into a Python environment, then install its
Chromium browser or pass --channel chrome. Pass --axe with a local copy of
axe.min.js to include the automated WCAG 2.1 AA scan. The staged mode builds
StartWiz in a temporary directory and renders READMEs with GitHub-flavored
Markdown. The live mode reads the default-branch README rendered by GitHub.
"""

import argparse
import asyncio
import csv
import io
import json
import mimetypes
import re
import shutil
import subprocess
from collections import defaultdict
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.parse import unquote, urldefrag, urlsplit
from xml.etree import ElementTree

from playwright.async_api import async_playwright, expect


HOST = 'https://batchrouter.github.io/'
GITHUB = 'https://github.com/BatchRouter/'
README_HOST = 'https://wiz-readmes.example/'
ROUTES = {name: [''] for name in (
    'CoreWiz', 'StartWiz', 'SpaceWiz', 'SearchWiz', 'CopyWiz', 'ZipWiz', 'McpWiz',
)}
ROUTES['CopyWiz'].append('research.html')
ROUTES['ZipWiz'] += ['research/', 'research/release/'] + [
    f'research/lab/combinations/{slug}.html' for slug in (
        'combinations', 'software', 'scores', 'top5', 'benchmarks',
    )
]
PAGES = {f'{product}/{path}' for product, routes in ROUTES.items() for path in routes}
SECTIONS = [
    'Install', 'Quick start', 'Features', 'Research and benchmarks',
    'Build from source', 'The Wiz family', 'License',
]
WIDTHS = (1440, 390, 320)
INSTALLERS = {
    'CopyWiz': ('install.ps1', 'install.sh'),
    'SearchWiz': ('install.ps1', 'install.sh'),
    'SpaceWiz': ('install.ps1', 'install.sh'),
    'ZipWiz': ('install.sh',),
}


def stage_startwiz(worktrees, temp):
    original = worktrees / 'StartWiz'
    preview = temp / 'StartWiz'
    preview.mkdir()
    for folder in ('src', 'scripts'):
        shutil.copytree(original / folder, preview / folder)
    shutil.copyfile(original / 'LICENSE', preview / 'LICENSE')
    subprocess.run(['node', 'scripts/build.mjs'], cwd=preview, check=True)
    return preview / 'dist'


def worktree_routes(worktrees, startwiz):
    from cmarkgfm import github_flavored_markdown_to_html
    from cmarkgfm.cmark import Options

    readmes = {}
    for product in ROUTES:
        source = (worktrees / product / 'README.md').read_text(encoding='utf-8')
        rendered = github_flavored_markdown_to_html(source, Options.CMARK_OPT_UNSAFE)
        readmes[product] = f'''<!doctype html><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<style>article {{max-width: 880px; margin: auto; font: 16px/1.5 system-ui}}
img {{max-width: 100%; height: auto}} pre {{overflow: auto}}</style>
<article class="markdown-body">{rendered}</article>'''

    async def serve(route):
        url = urlsplit(route.request.url)
        product, _, relative = unquote(url.path[1:]).partition('/')
        if product not in ROUTES:
            await route.fulfill(status=404, body='Unknown project')
            return
        repo = worktrees / product
        if url.hostname == urlsplit(README_HOST).hostname:
            if not relative:
                await route.fulfill(content_type='text/html; charset=utf-8', body=readmes[product])
                return
            base = repo
        elif relative in INSTALLERS.get(product, ()):
            base = repo
        else:
            base = startwiz if product == 'StartWiz' else repo / 'site'
        target = (base / relative).resolve()
        if target.is_dir():
            target /= 'index.html'
        if not target.is_relative_to(base.resolve()) or not target.is_file():
            await route.fulfill(status=404, body='Missing published file')
            return
        media = mimetypes.guess_type(target.name)[0] or 'application/octet-stream'
        if target.suffix in ('.html', '.css', '.js'):
            media += '; charset=utf-8'
        await route.fulfill(path=target, content_type=media)

    return serve


PAGE_DETAILS = '''() => {
  const contents = key => document.querySelector(`meta[name="${key}"],meta[property="${key}"]`)?.content;
  const labels = ['description', 'og:title', 'og:description', 'og:image', 'og:image:alt',
    'og:url', 'og:type', 'og:image:width', 'og:image:height', 'twitter:card', 'twitter:title',
    'twitter:description', 'twitter:image', 'twitter:image:alt'];
  const links = selector => [...document.querySelectorAll(selector)].map(a => a.href);
  const counts = selector => document.querySelectorAll(selector).length;
  const clipped = selector => [...document.querySelectorAll(selector)].filter(node => {
    const bounds = node.getBoundingClientRect();
    return !node.checkVisibility() || bounds.left < 0 || bounds.right > innerWidth + 1
      || node.scrollWidth > node.clientWidth + 1;
  }).map(node => node.textContent.trim());
  return {
    title: document.title,
    markup: {main: counts('main'), h1: counts('h1'), header: counts('.wiz-header'), footer: counts('.wiz-footer')},
    canonical: document.querySelector('link[rel="canonical"]')?.href,
    metadata: Object.fromEntries(labels.map(key => [key, contents(key) || ''])),
    schema: [...document.querySelectorAll('script[type="application/ld+json"]')].map(s => s.textContent),
    font: {family: getComputedStyle(document.body).fontFamily, size: getComputedStyle(document.body).fontSize,
      lineHeight: getComputedStyle(document.body).lineHeight, loaded: document.fonts.check('16px "Wiz Inter"'),
      localFaces: [...document.fonts].filter(font => font.family === 'Wiz Inter' && font.status === 'loaded').length},
    heading: getComputedStyle(document.querySelector('h1') || document.body).fontWeight,
    scrollWidth: document.documentElement.scrollWidth,
    reducedMotion: matchMedia('(prefers-reduced-motion: reduce)').matches,
    smoothScroll: getComputedStyle(document.documentElement).scrollBehavior === 'smooth',
    fontsAnimating: document.getAnimations().filter(a => a.effect?.target?.closest('.wiz-header,.wiz-footer')).length,
    ids: [...document.querySelectorAll('[id]')].map(n => n.id),
    links: links('a[href]'),
    footerLinks: links('.wiz-footer a[href]'),
    headerLinks: links('.wiz-header a[href]'),
    clipped: clipped('.wiz-header a[href]:not(.wiz-skip), main h1'),
    images: [...document.querySelectorAll('img')].map(i => ({src: i.src, alt: i.getAttribute('alt')})),
  };
}'''


async def keyboard(page):
    await page.keyboard.press('Tab')
    first = await page.evaluate('''() => {
      const el = document.activeElement, style = getComputedStyle(el), bounds = el.getBoundingClientRect();
      return {skip: el.matches('.wiz-skip'), href: el.getAttribute('href'), focusVisible: el.matches(':focus-visible'),
        onScreen: el.checkVisibility() && bounds.top >= 0 && bounds.bottom <= innerHeight,
        outlined: (style.outlineStyle !== 'none' && parseFloat(style.outlineWidth) > 0) || style.boxShadow !== 'none'};
    }''')
    await page.keyboard.press('Enter')
    first['activated'] = await page.evaluate('''() =>
      !!location.hash && document.activeElement === document.getElementById(location.hash.slice(1))''')
    return first


async def audit_page(context, args, route, width):
    page = await context.new_page()
    await page.set_viewport_size({'width': width, 'height': 900})
    failed = []
    page_errors = []
    page.on('response', lambda r: failed.append(f'{r.status} {r.url}') if r.status >= 400 and r.url.startswith(HOST) else None)
    page.on('pageerror', lambda error: page_errors.append(str(error)))
    details = {'route': route, 'width': width, 'errors': []}
    errors = details['errors']
    try:
        response = await page.goto(HOST + route, wait_until='load')
        if not response.ok:
            errors.append(f'HTTP {response.status}')
            return details
        await page.evaluate('document.fonts.ready')
        details.update(await page.evaluate(PAGE_DETAILS))
        for label, amount in details['markup'].items():
            if amount != 1:
                errors.append(f'Expected one {label}; found {amount}')
        if width < details['scrollWidth']:
            errors.append(f'Document scrolls horizontally to {details["scrollWidth"]}px')
        if not details['reducedMotion'] or details['smoothScroll'] or details['fontsAnimating']:
            errors.append('Reduced-motion mode still has smooth scrolling or chrome animation')
        if not details['font']['localFaces']:
            errors.append('The common local Inter font did not load')
        if (details['font']['size'], details['font']['lineHeight'], details['heading']) != ('16px', '25.6px', '680'):
            errors.append(f"Unexpected body size/line height or H1 weight: {details['font']['size']}/{details['font']['lineHeight']}, {details['heading']}")
        if details['clipped']:
            errors.append(f"Clipped heading or header link: {details['clipped']}")
        if any(image['alt'] is None for image in details['images']):
            errors.append('At least one image omits its alt attribute')
        if set(HOST + product + '/' for product in ROUTES) - set(details['footerLinks']):
            errors.append('The footer does not link to all seven projects')
        if 'https://batchrouter.com' not in {url.rstrip('/') for url in details['footerLinks']}:
            errors.append('The footer does not link to BatchRouter')
        if len(details['ids']) != len(set(details['ids'])):
            errors.append('Duplicate element ID')
        if args.screenshots and width != 320:
            name = route.rstrip('/').replace('/', '--')
            await page.screenshot(path=args.screenshots / f'{name}-{width}.png', animations='disabled')
        if width in (1440, 390) and args.axe:
            await page.add_script_tag(path=args.axe)
            details['axe'] = await page.evaluate('''async () => {
              const {violations} = await axe.run({runOnly: {type:'tag', values: ['wcag2a','wcag2aa','wcag21a','wcag21aa']}});
              return violations.map(v => ({id: v.id, nodes: v.nodes.map(n => [n.target, n.failureSummary])}));
            }''')
            errors.extend(f"axe {rule['id']}: {len(rule['nodes'])} element(s)" for rule in details['axe'])
        details['keyboard'] = await keyboard(page)
        if not all(details['keyboard'].get(key) for key in ('skip', 'activated', 'focusVisible', 'outlined', 'onScreen')):
            errors.append(f'Skip link keyboard check: {details["keyboard"]}')
        errors.extend(failed + page_errors)
        return details
    finally:
        await page.close()


async def asset(context, url):
    page = await context.new_page()
    try:
        result = await page.goto(url, wait_until='load')
        image = page.locator('img').first
        size = await image.evaluate('img => [img.naturalWidth, img.naturalHeight]') if await image.count() else []
        return {'url': url, 'status': result.status, 'type': result.headers.get('content-type'), 'size': size}
    finally:
        await page.close()


async def sitemap(context, product):
    url = f'{HOST}{product}/sitemap.xml'
    page = await context.new_page()
    try:
        response = await page.goto(url, wait_until='load')
        if not response.ok:
            raise ValueError(f'HTTP {response.status}')
        xml = ElementTree.fromstring(await response.body())
        links = [node.text for node in xml.findall('.//{*}loc')]
        expected = [f'{HOST}{product}/{path}' for path in ROUTES[product]]
        if sorted(links) != sorted(expected):
            raise ValueError(f'Expected {expected}; received {links}')
        return {'url': url, 'entries': links}
    finally:
        await page.close()


async def readme(context, args, product):
    page = await context.new_page()
    await page.set_viewport_size({'width': 390, 'height': 900})
    try:
        url = f'{README_HOST}{product}/' if args.worktrees else GITHUB + product
        response = await page.goto(url, wait_until='load')
        if not response.ok:
            raise ValueError(f'HTTP {response.status}')
        document = page.locator('article.markdown-body').first
        heading = await document.locator('h1').all_text_contents()
        sections = await document.locator('h2').all_text_contents()
        images = []
        for image in await document.locator('img').all():
            await image.scroll_into_view_if_needed()
            await image.evaluate('img => img.decode().catch(() => {})')
            images.append(await image.evaluate('''i => ({url: i.src, alt: i.getAttribute('alt'),
              width: i.naturalWidth, height: i.naturalHeight})'''))
        errors = []
        if [title.strip() for title in heading] != [product]:
            errors.append(f'Unexpected H1: {heading}')
        if [title.strip() for title in sections] != SECTIONS:
            errors.append(f'Unexpected H2 sequence: {sections}')
        if not any(image['alt'] and image['width'] >= 300 for image in images):
            errors.append('No descriptive product visual decoded')
        errors.extend(f"Image failed to decode: {image['url']}" for image in images if not image['width'])
        if args.screenshots:
            await page.evaluate('window.scrollTo(0, 0)')
            await page.screenshot(path=args.screenshots / f'{product}-README-390.png', animations='disabled')
        return {'url': url, 'heading': heading, 'sections': sections, 'images': images, 'errors': errors}
    finally:
        await page.close()


async def startwiz_controls(page):
    accent = await page.locator('.wiz-action').evaluate('el => getComputedStyle(el).backgroundColor')
    if accent != 'rgb(247, 213, 111)':
        raise ValueError(f'Expected the warm gold StartWiz action; received {accent}')
    windows = page.locator('#platform-windows')
    await windows.check()
    await windows.press('ArrowRight')
    await expect(page.locator('#platform-macos')).to_be_checked()
    await page.locator('#platform-macos').press('ArrowRight')
    await expect(page.locator('#platform-linux')).to_be_checked()
    await expect(page.locator('.platform-download.linux:visible')).to_have_count(5)
    await expect(page.locator('.platform-download.windows:visible')).to_have_count(0)
    details = page.locator('.platform-download.linux .options').first
    await details.locator('summary').press('Enter')
    await expect(details).to_have_attribute('open', '')
    await expect(details.locator('code').first).to_be_visible()
    await expect(page.locator('#verify').locator('..')).to_contain_text('sha256sum')
    await expect(page.get_by_role('link', name='SHA-256 manifest', exact=False)).to_have_count(5)
    return 'Keyboard platform filter, five Linux products, expandable install command and five checksum manifests'


async def copywiz_research(page):
    link = page.locator('a[download][href$=".csv"]').first
    await link.evaluate('''a => a.addEventListener('click', event => {
      event.preventDefault();
      a.dataset.auditActivated = 'true';
    }, {once: true})''')
    await link.press('Enter')
    await expect(link).to_have_attribute('data-audit-activated', 'true')
    data = await link.evaluate('''async a => {
      const response = await fetch(a.href);
      if (!response.ok) throw new Error(`CSV returned HTTP ${response.status}`);
      return response.text();
    }''')
    rows = list(csv.reader(io.StringIO(data)))
    if len(rows) < 2 or len(rows[0]) < 2:
        raise ValueError('The benchmark CSV contains no tabulated trials')
    return f'Keyboard activated the download link and the CSV served {len(rows) - 1} data rows'


async def spacewiz_demo(page):
    await page.locator('#treemap [data-name="Media"]').press('Enter')
    await expect(page.locator('#demo-path')).to_contain_text('Media')
    await expect(page.locator('#demo-path')).to_be_focused()
    film = page.locator('#treemap [data-name="Film.mov"]')
    await film.press('Enter')
    await expect(film).to_have_attribute('aria-pressed', 'true')
    await expect(page.locator('#demo-status')).to_contain_text('14 GB')
    await page.locator('#demo-back').press('Enter')
    await expect(page.locator('#demo-path')).to_have_text('Demo drive')
    return 'Keyboard opened Media, inspected the 14 GB film, and returned to the sample drive'


async def searchwiz_demo(page):
    query = page.locator('#demo-query')
    await page.get_by_role('link', name='Try filename search').press('Enter')
    await expect(query).to_be_focused()
    await expect(page.locator('#demo-results li')).to_have_count(4)
    await query.fill('project-cover')
    await expect(page.locator('#demo-results li')).to_have_count(1)
    await expect(page.locator('#demo-results')).to_contain_text('project-cover.png')
    await query.fill('audit-no-matches')
    await expect(page.locator('#demo-empty')).to_be_visible()
    return 'Keyboard entered sample search; verified four initial matches, one specific file and no-results feedback'


async def zipwiz_release(page):
    details = page.locator('main details').first
    await details.locator('summary').press('Enter')
    await expect(details).to_have_attribute('open', '')
    await expect(details.locator('table').first).to_be_visible()
    return 'Keyboard expanded additional released-version measurements'


async def zipwiz_catalog(page):
    cards = page.locator('[data-program]:visible')
    priority = await cards.count()
    await page.locator('#scope').select_option('all')
    total = await cards.count()
    await page.locator('#query').fill('dwarfs')
    await expect(cards).to_have_count(1)
    await expect(cards.first).to_have_attribute('data-program', 'dwarfs')
    await page.locator('#query').fill('audit-no-matches')
    await expect(page.locator('#no-results')).to_be_visible()
    await page.get_by_role('button', name='Reset filters').press('Enter')
    await expect(cards).to_have_count(priority)
    if not 0 < priority < total:
        raise ValueError('The priority catalog should contain fewer entries')
    return f'Filtered {total} catalog entries down to one match and verified empty state and reset'


async def zipwiz_explorer(page):
    await page.goto(page.url + '#program=7-Zip', wait_until='load')
    await expect(page.locator('#measured-programs button[value="7-Zip"]')).to_have_attribute('aria-pressed', 'true')
    await expect(page.locator('#program')).to_have_value('7-Zip')
    await expect(page.locator('#table-scope')).to_have_value('all')
    view = page.locator('#view-tabs button[value="size"]')
    await view.press('Enter')
    await expect(view).to_have_attribute('aria-pressed', 'true')
    await expect(page.locator('#table-body tr').first).to_be_visible()
    await page.locator('#score-preset').select_option('smallest')
    await expect(page.locator('#score-weights')).to_contain_text('100')
    await page.locator('#query').fill('audit-no-matches')
    await expect(page.locator('#empty-table')).to_be_visible()
    await page.locator('#query').clear()
    await expect(page.locator('#table-body tr').first).to_be_visible()
    return 'Program filter deep link, keyboard chart mode, scoring preset and result search recovery'


async def zipwiz_scores(page):
    preset = page.locator('#preset')
    await expect(page.locator('.board[data-preset="Balanced"]').first).to_be_visible()
    await preset.press('End')
    await expect(page.locator('.board[data-preset="Smallest"]').first).to_be_visible()
    await expect(page.locator('.board[data-preset="Balanced"]').first).to_be_hidden()
    await expect(page.locator('#description')).to_contain_text('Size 100%')
    return 'Keyboard changed the preset and recalculated the cross-workload leaderboard'


async def interaction(context, route, check, width):
    page = await context.new_page()
    await page.set_viewport_size({'width': width, 'height': 900})
    try:
        response = await page.goto(HOST + route, wait_until='load')
        if not response.ok:
            raise ValueError(f'HTTP {response.status}')
        evidence = await check(page)
        return {'route': route, 'width': width, 'evidence': evidence}
    finally:
        await page.close()


async def zipwiz_receipts(context):
    base = HOST + 'ZipWiz/research/lab/'
    response = await context.request.get(base + 'SNAPSHOT.json')
    if not response.ok:
        raise ValueError(f'ZipWiz Lab manifest returned HTTP {response.status}')
    manifest = await response.json()
    await response.dispose()
    hashes = manifest['publishedSha256']
    if len(hashes) != 185:
        raise ValueError(f'Expected 185 Lab receipt hashes; found {len(hashes)}')
    known_views = {Path(route).name for route in ROUTES['ZipWiz'] if '/combinations/' in route}
    gate = asyncio.Semaphore(10)

    async def verify(path, expected):
        published = f'snapshot-pages/{Path(path).name}.txt' if path.startswith('combinations/') and Path(path).name in known_views else path
        async with gate:
            result = await context.request.get(base + published)
            try:
                if not result.ok:
                    return f'{published}: HTTP {result.status}'
                if sha256(await result.body()).hexdigest() != expected:
                    return f'{published}: SHA-256 differs from the manifest'
            finally:
                await result.dispose()
        return None

    results = await asyncio.gather(*(verify(path, expected) for path, expected in hashes.items()))
    return {'url': base + 'SNAPSHOT.json', 'count': len(hashes), 'errors': [item for item in results if item]}


def check_discovery(report):
    pages = {HOST + page['route']: page for page in report['pages'] if page.get('width') == 1440 and 'links' in page}
    titles = defaultdict(list)
    descriptions = defaultdict(list)
    assets = set()
    for url, page in pages.items():
        titles[page['title']].append(page)
        meta = page['metadata']
        descriptions[meta['description']].append(page)
        errors = page['errors']
        if not page['title'] or page.get('canonical') != url or meta['og:url'] != url:
            errors.append('Title, canonical, or Open Graph URL is missing or incorrect')
        if missing := [key for key, value in meta.items() if not value]:
            errors.append(f'Missing metadata: {", ".join(missing)}')
        if (meta['og:image:width'], meta['og:image:height']) != ('1200', '630'):
            errors.append('Open Graph does not declare 1200×630 preview dimensions')
        for key in ('og:image', 'twitter:image'):
            if meta[key] and meta[key].startswith('https://'):
                assets.add(meta[key])
            elif meta[key]:
                errors.append(f'Social image must be an absolute HTTPS URL: {meta[key]}')
        if not page['schema']:
            errors.append('No JSON-LD')
        for source in page['schema']:
            try:
                data = json.loads(source)
                if data.get('@context') != 'https://schema.org' or not (data.get('@type') or data.get('@graph')):
                    errors.append('JSON-LD lacks a Schema.org context or type')
            except (ValueError, AttributeError) as error:
                errors.append(f'Invalid JSON-LD: {error}')
        for link in set(page['links']):
            target, fragment = urldefrag(link)
            if target.endswith('/benchmarks.html') and re.fullmatch(r'(program|surface)=.+', fragment):
                continue  # The explorer handles these as filter states, not element IDs.
            if target in pages and fragment and unquote(fragment) not in pages[target]['ids']:
                errors.append(f'Broken site fragment: {link}')
    for field in (titles, descriptions):
        for text, duplicates in field.items():
            if text and len(duplicates) > 1:
                for page in duplicates:
                    page['errors'].append(f'Duplicate title or description: {text}')
    return assets


async def run(args, temp):
    report = {'pages': [], 'sitemaps': [], 'readmes': [], 'social_images': [], 'interactions': [], 'lab_receipts': []}
    async with async_playwright() as playwright:
        browser = await playwright.chromium.launch(channel=args.channel)
        report['chromium'] = browser.version
        context = await browser.new_context(reduced_motion='reduce')
        context.set_default_timeout(12000)
        context.set_default_navigation_timeout(20000)
        if args.worktrees:
            startwiz = stage_startwiz(args.worktrees, temp)
            serve = worktree_routes(args.worktrees, startwiz)
            await context.route(HOST + '**', serve)
            await context.route(README_HOST + '**', serve)
        gate = asyncio.Semaphore(5)

        async def bounded(label, check, *parameters):
            async with gate:
                try:
                    timeout = 120 if check is zipwiz_receipts else 35
                    return await asyncio.wait_for(check(context, *parameters), timeout)
                except TimeoutError:
                    return {'check': label, 'errors': ['Verification timed out']}
                except Exception as error:
                    return {'check': label, 'errors': [str(error)]}

        report['pages'] = await asyncio.gather(*(
            bounded(f'{url} at {width}px', audit_page, args, url, width)
            for url in sorted(PAGES) for width in WIDTHS
        ))
        images = check_discovery(report)
        report['social_images'] = await asyncio.gather(*(bounded(url, asset, url) for url in sorted(images)))
        for image in report['social_images']:
            if not (image.get('status') == 200 and image.get('type', '').startswith('image/') and image.get('size') == [1200, 630]):
                image.setdefault('errors', []).append('Social preview did not decode at 1200×630')
        report['sitemaps'] = await asyncio.gather(*(bounded(p, sitemap, p) for p in ROUTES))
        report['readmes'] = await asyncio.gather(*(bounded(p, readme, args, p) for p in ROUTES))
        controls = {
            'StartWiz/': startwiz_controls,
            'SpaceWiz/': spacewiz_demo,
            'SearchWiz/': searchwiz_demo,
            'CopyWiz/research.html': copywiz_research,
            'ZipWiz/research/release/': zipwiz_release,
            'ZipWiz/research/lab/combinations/software.html': zipwiz_catalog,
            'ZipWiz/research/lab/combinations/benchmarks.html': zipwiz_explorer,
            'ZipWiz/research/lab/combinations/scores.html': zipwiz_scores,
        }
        report['interactions'] = await asyncio.gather(*(
            bounded(f'{url} at {width}px', interaction, url, check, width)
            for url, check in controls.items() for width in (1440, 320)
        ))
        if not args.worktrees:
            report['lab_receipts'] = [await bounded('ZipWiz Lab receipt hashes', zipwiz_receipts)]
        await browser.close()
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--worktrees', type=Path, help='Parent folder of the seven Wiz worktrees')
    parser.add_argument('--channel', help='Chromium channel, e.g. chrome; defaults to Playwright Chromium')
    parser.add_argument('--axe', type=Path, help='Local axe.min.js for WCAG 2.1 AA scans')
    parser.add_argument('--screenshots', type=Path, help='Write desktop/mobile screenshots to this directory')
    parser.add_argument('--report', type=Path, help='Write the full browser results to this JSON file')
    args = parser.parse_args()
    if args.worktrees:
        args.worktrees = args.worktrees.resolve()
    if args.screenshots:
        args.screenshots.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix='wiz-presentation-') as tmp:
        report = asyncio.run(run(args, Path(tmp)))
    if args.report:
        args.report.write_text(json.dumps(report, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')
    errors = 0
    for group, entries in report.items():
        if group == 'chromium':
            print(f'Chromium {entries}')
            continue
        print(f'{group}: {len(entries)} checked')
        for entry in entries:
            source = entry.get('route', entry.get('url', entry.get('check')))
            for error in entry.get('errors', []):
                errors += 1
                print(f'  {source} {entry.get("width", "")} {error}')
    return bool(errors)


if __name__ == '__main__':
    raise SystemExit(main())
