---
title: "sortRange(_:options:usingComparator:)"
path: /documentation/foundation/nsmutableorderedset/sortrange(_:options:usingcomparator:)
url: https://developer.apple.com/documentation/foundation/nsmutableorderedset/sortrange(_:options:usingcomparator:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sortRange(_:options:usingComparator:)

*Instance Method*

Sorts the specified range of the mutable ordered set using the specified options and the comparison method specified by a given comparator block.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func sortRange(_ range: NSRange, options opts: NSSortOptions = [], usingComparator cmptr: (Any, Any) -> ComparisonResult)
```

## Parameters

- `range`: The range to sort.
- `opts`: A bitmask that specifies the options for the sort (whether it should be performed concurrently and whether it should be performed stably).
- `cmptr`: A comparator block.

## See Also

### Sorting Entries

- [`sort(using:)`](sort(using_)~19da7e.md) — Sorts the receiving ordered set using a given array of sort descriptors.
- [`sort(comparator:)`](sort(comparator_)~7a5f69.md) — Sorts the mutable ordered set using the comparison method specified by the comparator block.
- [`sort(options:usingComparator:)`](sort(options_usingcomparator_)~704d33.md) — Sorts the mutable ordered set using the specified options and the comparison method specified by a given comparator block.
