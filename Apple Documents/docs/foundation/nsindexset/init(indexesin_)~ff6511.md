---
title: "init(indexesIn:)"
path: /documentation/foundation/nsindexset/init(indexesin:)
url: https://developer.apple.com/documentation/foundation/nsindexset/init(indexesin:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(indexesIn:)

*Initializer*

Initializes an allocated [`NSIndexSet`](../nsindexset.md) object with an index range.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(indexesIn range: NSRange)
```

## Parameters

- `range`: An index range. Must be in the range `0 .. NSNotFound - 1`..

## Return Value

Initialized [`NSIndexSet`](../nsindexset.md) object with `indexRange`.

## Discussion

This method raises an [`rangeException`](../nsexceptionname/rangeexception.md) when `indexRange` would add an index that exceeds the maximum allowed value for unsigned integers.

The resulting index set has a [`firstIndex`](firstindex.md) equal to the `location` of `indexRange`, and a [`count`](count.md) equal to the `length` of `indexRange`. Specifying a zero-length range results in an empty index set.

This method is a designated initializer for [`NSIndexSet`](../nsindexset.md).

## See Also

### Creating Index Sets

- [`init(index:)`](init(index_)~acb784.md) — Initializes an allocated [`NSIndexSet`](../nsindexset.md) object with an index.
- [`init(indexSet:)`](init(indexset_)~97a5f3.md) — Initializes an allocated [`NSIndexSet`](../nsindexset.md) object with an index set.
