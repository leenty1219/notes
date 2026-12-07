---
title: "indexSetWithIndexesInRange:"
path: /documentation/foundation/nsindexset/indexsetwithindexesinrange:
url: https://developer.apple.com/documentation/foundation/nsindexset/indexsetwithindexesinrange:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# indexSetWithIndexesInRange:

*Type Method*

Creates an index set with an index range.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) indexSetWithIndexesInRange:(NSRange) range;
```

## Parameters

- `range`: An index range. Must be in the range `0 .. NSNotFound - 1`.

## Return Value

[`NSIndexSet`](../nsindexset.md) object containing `indexRange`.

## Discussion

The resulting index set has a [`firstIndex`](firstindex.md) equal to the `location` of `indexRange`, and a [`count`](count.md) equal to the `length` of `indexRange`. Specifying a zero-length range results in an empty index set.

## See Also

### Creating Index Sets

- [`indexSet`](indexset.md) — Creates an empty index set.
- [`indexSetWithIndex:`](indexsetwithindex_~2668af.md) — Creates an index set with an index.
- [`init(index:)`](init(index_)~acb784.md) — Initializes an allocated [`NSIndexSet`](../nsindexset.md) object with an index.
- [`init(indexesIn:)`](init(indexesin_)~ff6511.md) — Initializes an allocated [`NSIndexSet`](../nsindexset.md) object with an index range.
- [`init(indexSet:)`](init(indexset_)~97a5f3.md) — Initializes an allocated [`NSIndexSet`](../nsindexset.md) object with an index set.
