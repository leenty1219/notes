---
title: "sortedKeys"
path: /documentation/foundation/jsonserialization/writingoptions/sortedkeys
url: https://developer.apple.com/documentation/foundation/jsonserialization/writingoptions/sortedkeys
kind: property
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# sortedKeys

*Type Property*

Specifies that the output sorts keys in lexicographic order.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
static var sortedKeys: JSONSerialization.WritingOptions { get }
```

## See Also

### Formatting JSON

- [`fragmentsAllowed`](fragmentsallowed.md) — Specifies that the parser should allow top-level objects that aren’t arrays or dictionaries.
- [`prettyPrinted`](prettyprinted.md) — Specifies that the output uses white space and indentation to make the resulting data more readable.
- [`withoutEscapingSlashes`](withoutescapingslashes.md) — Specifies that the output doesn’t prefix slash characters with escape characters.
