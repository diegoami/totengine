# Track G fragment: browser input and artwork reliability

## CHANGELOG.md

Under `[Unreleased]`:

```md
### Fixed
- Browser client: a click or key now applies only to the screen on show. While
  a newer screen is loading its artwork, gameplay input is refused, never
  queued (#498).
- Browser client: a failed artwork request is retried every few seconds
  instead of staying failed until the page is reloaded (#499).
- Browser client: a tab left open across a server restart asks to be reloaded
  (#291).

### Added
- The browser page shows the version and short commit it was built from
  (`unknown` without git) (#291).
```

## docs/scenario-engine-baseline.json

In `source_sha256`:

```json
    "crates/totui/src/client/play.js": "548653c57bf4721b06b027ac24448321fe7371ec5addffa9f6ee438335195b20",
```

Change record:

```json
    {
      "change": "#498/#499/#291 browser input, artwork retry and stale-tab notice",
      "files": [
        "crates/totui/src/client/play.js"
      ],
      "finding": "Browser adapter only. Screen input carries the painted frame's revision and is refused while a newer frame loads, failed sprite requests are retried, and a refused launch token asks for a reload. No new input kind, order, rule, checkpoint field or scenario coverage."
    }
```

## Makefile

Optional. The check needs Node with Playwright and Chromium, which `make test`
does not require today, so a separate target is the safer form:

```make
check-browser:
	node tools/check_browser_paint.cjs
```

(add `check-browser` to `.PHONY`). No CI line: CI installs no browser.
