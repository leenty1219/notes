---
title: "diacriticInsensitive"
path: /documentation/foundation/nscomparisonpredicate/options-swift.struct/diacriticinsensitive
url: https://developer.apple.com/documentation/foundation/nscomparisonpredicate/options-swift.struct/diacriticinsensitive
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# diacriticInsensitive

*Type Property*

A diacritic-insensitive predicate.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var diacriticInsensitive: NSComparisonPredicate.Options { get }
```

## Discussion

You represent this option in a predicate format string using a `[d]` following a string operation (for example, `"naïve" like[d] "naive"`).

## See Also

### Constants

- [`caseInsensitive`](caseinsensitive.md) — A case-insensitive predicate.
- [`normalized`](normalized.md) — A predicate that indicates you’ve preprocessed the strings to compare.
