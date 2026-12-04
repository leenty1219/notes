---
title: "loadSuites(from:)"
path: /documentation/foundation/nsscriptsuiteregistry/loadsuites(from:)
url: https://developer.apple.com/documentation/foundation/nsscriptsuiteregistry/loadsuites(from:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# loadSuites(from:)

*Instance Method*

Loads the suite definitions in bundle `aBundle`, invoking [`loadSuite(with:from:)`](loadsuite(with_from_)~ac771c.md) for each suite found.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func loadSuites(from bundle: Bundle)
```

## Discussion

If errors occur while method is parsing a suite-definition file, the method logs error messages to the console.

## See Also

### Loading Suites

- [`loadSuite(with:from:)`](loadsuite(with_from_)~ac771c.md) — Loads the suite definition encapsulated in `dictionary`; previously, this suite definition was parsed from a `.scriptSuite` property list contained in a framework or in `bundle`.
