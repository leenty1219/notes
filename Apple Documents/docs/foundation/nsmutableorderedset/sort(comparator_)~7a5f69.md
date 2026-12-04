---
title: "sort(comparator:)"
path: /documentation/foundation/nsmutableorderedset/sort(comparator:)
url: https://developer.apple.com/documentation/foundation/nsmutableorderedset/sort(comparator:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sort(comparator:)

*Instance Method*

Sorts the mutable ordered set using the comparison method specified by the comparator block.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func sort(comparator cmptr: (Any, Any) -> ComparisonResult)
```

## Parameters

- `cmptr`: A comparator block.

## See Also

### Sorting Entries

- [`sort(using:)`](sort(using_)~19da7e.md) — Sorts the receiving ordered set using a given array of sort descriptors.
- [`sort(options:usingComparator:)`](sort(options_usingcomparator_)~704d33.md) — Sorts the mutable ordered set using the specified options and the comparison method specified by a given comparator block.
- [`sortRange(_:options:usingComparator:)`](sortrange(__options_usingcomparator_)~cea0f3.md) — Sorts the specified range of the mutable ordered set using the specified options and the comparison method specified by a given comparator block.
