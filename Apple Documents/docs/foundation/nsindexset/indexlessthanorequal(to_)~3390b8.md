---
title: "indexLessThanOrEqual(to:)"
path: /documentation/foundation/nsindexset/indexlessthanorequal(to:)
url: https://developer.apple.com/documentation/foundation/nsindexset/indexlessthanorequal(to:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# indexLessThanOrEqual(to:)

*Instance Method*

Returns either the closest index in the index set that is less than or equal to a specific index or the not-found indicator.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func indexLessThanOrEqual(to value: Int) -> Int
```

## Parameters

- `value`: Index being inquired about.

## Return Value

Closest index in the index set less than or equal to `index`; NSNotFound when the index set contains no qualifying index.

## See Also

### Getting Indexes

- [`firstIndex`](firstindex.md) — The first index in the index set.
- [`lastIndex`](lastindex.md) — The last index in the index set.
- [`indexLessThanIndex(_:)`](indexlessthanindex(__)~f1578f.md) — Returns either the closest index in the index set that is less than a specific index or the not-found indicator.
- [`indexGreaterThanOrEqual(to:)`](indexgreaterthanorequal(to_)~a861af.md) — Returns either the closest index in the index set that is greater than or equal to a specific index or the not-found indicator.
- [`indexGreaterThanIndex(_:)`](indexgreaterthanindex(__)~6391a6.md) — Returns either the closest index in the index set that is greater than a specific index or the not-found indicator.
- [`getIndexes(_:maxCount:inIndexRange:)`](getindexes(__maxcount_inindexrange_)~075cf3.md) — The index set fills an index buffer with the indexes contained both in the index set and in an index range, returning the number of indexes copied.
