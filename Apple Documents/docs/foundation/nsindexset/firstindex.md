---
title: "firstIndex"
path: /documentation/foundation/nsindexset/firstindex
url: https://developer.apple.com/documentation/foundation/nsindexset/firstindex
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# firstIndex

*Instance Property*

The first index in the index set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var firstIndex: Int { get }
```

## Discussion

First index in the index set or NSNotFound when the index set is empty.

## See Also

### Getting Indexes

- [`lastIndex`](lastindex.md) — The last index in the index set.
- [`indexLessThanIndex(_:)`](indexlessthanindex(__)~f1578f.md) — Returns either the closest index in the index set that is less than a specific index or the not-found indicator.
- [`indexLessThanOrEqual(to:)`](indexlessthanorequal(to_)~3390b8.md) — Returns either the closest index in the index set that is less than or equal to a specific index or the not-found indicator.
- [`indexGreaterThanOrEqual(to:)`](indexgreaterthanorequal(to_)~a861af.md) — Returns either the closest index in the index set that is greater than or equal to a specific index or the not-found indicator.
- [`indexGreaterThanIndex(_:)`](indexgreaterthanindex(__)~6391a6.md) — Returns either the closest index in the index set that is greater than a specific index or the not-found indicator.
- [`getIndexes(_:maxCount:inIndexRange:)`](getindexes(__maxcount_inindexrange_)~075cf3.md) — The index set fills an index buffer with the indexes contained both in the index set and in an index range, returning the number of indexes copied.
