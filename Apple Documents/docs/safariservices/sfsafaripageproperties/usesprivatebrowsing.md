---
title: "usesPrivateBrowsing"
path: /documentation/safariservices/sfsafaripageproperties/usesprivatebrowsing
url: https://developer.apple.com/documentation/safariservices/sfsafaripageproperties/usesprivatebrowsing
kind: property
module: Safari Services
platforms: "macOS 10.12+"
---

# usesPrivateBrowsing

*Instance Property*

A Boolean value that indicates whether the page is using Safari Private Browsing.

**Availability:** macOS 10.12+

```swift
var usesPrivateBrowsing: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if active; otherwise [`false`](../../swift/false.md).

## See Also

### Getting the Safari Page Properties

- [`isActive`](isactive.md) — A Boolean value that indicates whether the page is currently active.
- [`title`](title.md) — The title of the page.
- [`url`](url.md) — Indicates the URL of the page.
