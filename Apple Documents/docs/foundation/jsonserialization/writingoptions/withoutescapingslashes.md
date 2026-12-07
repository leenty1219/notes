---
title: "withoutEscapingSlashes"
path: /documentation/foundation/jsonserialization/writingoptions/withoutescapingslashes
url: https://developer.apple.com/documentation/foundation/jsonserialization/writingoptions/withoutescapingslashes
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# withoutEscapingSlashes

*Type Property*

Specifies that the output doesn’t prefix slash characters with escape characters.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static var withoutEscapingSlashes: JSONSerialization.WritingOptions { get }
```

## See Also

### Formatting JSON

- [`fragmentsAllowed`](fragmentsallowed.md) — Specifies that the parser should allow top-level objects that aren’t arrays or dictionaries.
- [`prettyPrinted`](prettyprinted.md) — Specifies that the output uses white space and indentation to make the resulting data more readable.
- [`sortedKeys`](sortedkeys.md) — Specifies that the output sorts keys in lexicographic order.
