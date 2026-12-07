---
title: "prettyPrinted"
path: /documentation/foundation/jsonserialization/writingoptions/prettyprinted
url: https://developer.apple.com/documentation/foundation/jsonserialization/writingoptions/prettyprinted
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# prettyPrinted

*Type Property*

Specifies that the output uses white space and indentation to make the resulting data more readable.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var prettyPrinted: JSONSerialization.WritingOptions { get }
```

## Discussion

If this option isn’t set, the serialization generates the most compact possible JSON representation.

## See Also

### Formatting JSON

- [`fragmentsAllowed`](fragmentsallowed.md) — Specifies that the parser should allow top-level objects that aren’t arrays or dictionaries.
- [`sortedKeys`](sortedkeys.md) — Specifies that the output sorts keys in lexicographic order.
- [`withoutEscapingSlashes`](withoutescapingslashes.md) — Specifies that the output doesn’t prefix slash characters with escape characters.
