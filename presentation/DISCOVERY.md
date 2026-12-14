# Search and social previews for the Wiz sites

Edit [discovery.json](discovery.json) when you add a public page, change the scope of a page, or update a preview image. The manifest keeps a title, description, structured data type and a few supporting phrases from the page body for each route. Each site's shared preview lives at `assets/social-card.png` and measures 1200 × 630 pixels.

From CoreWiz, update the marked HTML head blocks and XML sitemaps in the respective repositories. The script looks for product checkouts in `projects/` when that directory exists, or beside CoreWiz. Use `--workspace` to point to a different directory containing the product checkouts. Add `--project ZipWiz`, for example, to work on one site.

```sh
python3 scripts/sync-discovery.py --write
python3 scripts/sync-discovery.py --check
```

DocWiz generates its own guides, metadata and sitemap from its documentation sources. Run the DocWiz build to regenerate them. The discovery script checks that generated output against the inventory and preserves its guide-specific structured data.

Check staged site files when a publish workflow transforms them. For example, run `npm run build` in StartWiz and check its actual output. Once Pages deploys the changes, check the HTTPS responses, static page metadata, crawlable links, sitemaps and social images.

```sh
python3 scripts/sync-discovery.py --project StartWiz --artifact projects/StartWiz/dist
python3 scripts/sync-discovery.py --published
```

Each sitemap lists the canonical authored HTML URLs under that product's GitHub Pages path. ZipWiz's text snapshots and data files remain linked as research evidence. Existing project `robots.txt` URLs point readers to the sitemaps. Crawlers read rules from `/robots.txt` at the hostname root. Sitemaps can help discovery, and search engines choose what to index. [Google sitemap guidance](https://developers.google.com/search/docs/crawling-indexing/sitemaps/build-sitemap) · [Google robots.txt specification](https://developers.google.com/crawling/docs/robots-txt/robots-txt-spec)

Software pages describe the app and freely available downloads. Google's software app rich result also requires a real review or rating. CoreWiz describes its developer site with `WebSite` metadata. Google's site-name feature applies only to domain or subdomain roots. [Google app structured data](https://developers.google.com/search/docs/appearance/structured-data/software-app) · [Google site names](https://developers.google.com/search/docs/appearance/site-names)
