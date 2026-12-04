---
title: "normalized"
path: /documentation/foundation/nscomparisonpredicate/options-swift.struct/normalized
url: https://developer.apple.com/documentation/foundation/nscomparisonpredicate/options-swift.struct/normalized
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# normalized

*Type Property*

A predicate that indicates you’ve preprocessed the strings to compare.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var normalized: NSComparisonPredicate.Options { get }
```

## Discussion

This option supersedes `NSCaseInsensitivePredicateOption` and `NSDiacriticInsensitivePredicateOption`, and is a performance optimization option.

You represent this option in a predicate format string using a `[n]` following a string operation (for example, `"WXYZlan" matches[n] ".lan"`).

## See Also

### Constants

- [`caseInsensitive`](caseinsensitive.md) — A case-insensitive predicate.
- [`diacriticInsensitive`](diacriticinsensitive.md) — A diacritic-insensitive predicate.
