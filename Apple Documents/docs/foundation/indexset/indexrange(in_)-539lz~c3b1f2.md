---
title: "indexRange(in:)"
path: /documentation/foundation/indexset/indexrange(in:)-539lz
url: https://developer.apple.com/documentation/foundation/indexset/indexrange(in:)-539lz
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# indexRange(in:)

*Instance Method*

Return a `Range<IndexSet.Index>` which can be used to subscript the index set.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func indexRange(in range: Range<IndexSet.Element>) -> Range<IndexSet.Index>
```

## Parameters

- `range`: The range of integers to include.

## Discussion

The resulting range is the range of the intersection of the integers in `range` with the index set. The resulting range will be `isEmpty` if the intersection is empty.

## See Also

### Manipulating Indexes

- [`startIndex`](startindex.md) — The beginning index in the set.
- [`endIndex`](endindex.md) — The ending index in the set.
- [`index(after:)`](index(after_)~976478.md) — Returns the index that follows the given index in the set.
- [`index(before:)`](index(before_)~ee7e99.md) — Returns the index that precedes the given index in the set.
- [`formIndex(after:)`](formindex(after_)~f2b9c5.md) — Modifies the given index to refer to the item after the one it currently refers to.
- [`formIndex(before:)`](formindex(before_)~8ea264.md) — Modifies the given index to refer to the item before the one it currently refers to.
