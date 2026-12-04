---
title: "indexSetWithIndex:"
path: /documentation/foundation/nsindexset/indexsetwithindex:
url: https://developer.apple.com/documentation/foundation/nsindexset/indexsetwithindex:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# indexSetWithIndex:

*Type Method*

Creates an index set with an index.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) indexSetWithIndex:(NSUInteger) value;
```

## Parameters

- `value`: An index. Must be in the range `0 .. NSNotFound - 1`.

## Return Value

[`NSIndexSet`](../nsindexset.md) object containing `index`.

## See Also

### Creating Index Sets

- [`indexSet`](indexset.md) — Creates an empty index set.
- [`indexSetWithIndexesInRange:`](indexsetwithindexesinrange_~808ccd.md) — Creates an index set with an index range.
- [`init(index:)`](init(index_)~acb784.md) — Initializes an allocated [`NSIndexSet`](../nsindexset.md) object with an index.
- [`init(indexesIn:)`](init(indexesin_)~ff6511.md) — Initializes an allocated [`NSIndexSet`](../nsindexset.md) object with an index range.
- [`init(indexSet:)`](init(indexset_)~97a5f3.md) — Initializes an allocated [`NSIndexSet`](../nsindexset.md) object with an index set.
