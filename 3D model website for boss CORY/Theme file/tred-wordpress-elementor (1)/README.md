# Tred → WordPress + Elementor conversion

This package converts your static "Tred" HTML template into a real WordPress
theme that's Elementor-compatible, while keeping the design **pixel-perfect**
by reusing your original CSS/JS/images exactly as they were.

## What's in this package

```
tred/                       ← WordPress theme folder (upload this whole folder)
  style.css                 ← theme header (required by WP)
  functions.php             ← enqueues your original css/js in the original order
  header.php                ← nav, off-canvas menu, search modal, contact popup
  footer.php                ← footer columns, wp_footer()
  page.php                  ← generic template used by Elementor-edited pages
  contact.php               ← your original mailer (typo in the recipient address fixed)
  template-home.php          ┐
  template-services.php      │  "static fallback" templates — each renders the
  template-gallery.php       │  original page instantly, with ZERO Elementor
  template-pricing.php       │  setup required. Good for a quick first deploy,
  template-process.php       │  or as a safety net.
  template-testimonials.php  ┘
  css/, js/, images/, videos/, favicon.ico   ← your original assets, untouched

elementor-templates/        ← import these into Elementor if you want to edit
  home.json                    pages visually. Each imports as one HTML widget
  services.json                 containing the original section markup, so it
  gallery.json                  renders identically and still uses Elementor's
  pricing.json                  drag-and-drop canvas — you can add new native
  process.json                  Elementor widgets above/below/around it.
  testimonials.json
```

## Why "HTML widget" instead of 100% native Elementor widgets?

This template relies on UIkit + Bootstrap + TweenMax + several custom JS files
for its sliders, scroll animations, off-canvas nav, and counters. Rebuilding
every slider/animation as native Elementor widgets by hand (with no live
WordPress site to test against) would very likely break those interactions.
Using Elementor's **HTML widget** to hold each page's original markup keeps
100% of the design and behavior intact, while still giving you a real,
editable Elementor page you can rearrange and extend. You can gradually
replace pieces with native Elementor widgets later, section by section.

## Install steps

1. **Upload the theme**
   - Zip the `tred/` folder and upload via *Appearance → Themes → Add New →
     Upload Theme*, or upload it via FTP/SFTP into `wp-content/themes/tred`.
   - Activate it under *Appearance → Themes*.
   - Install & activate the **Elementor** plugin from the Plugins screen.

2. **Important assumption:** the theme folder must be named exactly `tred`
   and WordPress installed at your domain root (not a subfolder), because
   asset/page links use root-relative paths like `/wp-content/themes/tred/images/...`
   and `/services/`. If your WP install lives in a subfolder (e.g.
   `example.com/blog`), tell me and I'll switch these to `home_url()`/
   `get_template_directory_uri()`-based PHP paths instead.

3. **Quick first deploy (no Elementor editing needed yet)**
   - Create 6 WordPress Pages with these exact slugs, and assign each the
     matching template from the *Page Attributes → Template* dropdown:
     | Page title    | Slug           | Template                      |
     |---------------|----------------|--------------------------------|
     | Home          | `home`         | Tred: Home (Static Fallback)   |
     | Services      | `services`     | Tred: Services (Static Fallback) |
     | Gallery       | `gallery`      | Tred: Gallery (Static Fallback) |
     | Pricing       | `pricing`      | Tred: Pricing (Static Fallback) |
     | Process       | `process`      | Tred: Process (Static Fallback) |
     | Testimonials  | `testimonials` | Tred: Testimonials (Static Fallback) |
   - Under *Settings → Reading*, set "Your homepage displays" → "A static
     page" → Homepage = **Home**.
   - Your site now looks exactly like the original template — nothing else
     required.

4. **Switch a page to Elementor (visual editing)**
   - Change that page's template back to the default **"Page"** template — Elementor pages must use the Page.php template that has `the_content()` in it (Page.php in this theme already does this).
   - Open the page with **Edit with Elementor**.
   - In Elementor, go to *Templates icon → My Templates → Import Templates*
     and upload the matching `.json` file from `elementor-templates/`.
   - Insert the imported template into the page, then Update/Publish.
   - You can now drag in additional Elementor widgets, or edit the HTML
     widget's content directly (Elementor → click the block → "Edit HTML").

5. **Contact form**
   - The popup "Get instant quote" form posts to
     `/wp-content/themes/tred/contact.php`, using PHP's built-in `mail()`
     function exactly like the original template — no WordPress plugin
     required. Test it after launch: many hosts silently spam-filter mail()
     sent with a `From:` address that doesn't match your real domain. If
     messages don't arrive, tell me and I'll switch it to `wp_mail()` or a
     proper SMTP-based sender.

## Known limitations to double check after import

- Some nav links (Blog, Sitemap, social icons) still point to `#` since
  those destination pages weren't part of the template files you gave me.
- The homepage content file is the largest one (all sections in one HTML
  widget) — if you'd like it split into separate Elementor sections per
  block (Hero / About / Services teaser / Process / Gallery / Pricing /
  Testimonials / Clients / Contact) so each is independently editable/
  re-orderable in Elementor, let me know and I'll split it.
