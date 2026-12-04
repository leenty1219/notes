---
title: "init(index:)"
path: /documentation/foundation/nsindexset/init(index:)
url: https://developer.apple.com/documentation/foundation/nsindexset/init(index:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(index:)

*Initializer*

Initializes an allocated [`NSIndexSet`](../nsindexset.md) object with an index.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(index value: Int)
```

## Parameters

- `value`: An index. Must be in the range `0 .. NSNotFound - 1`.

## Return Value

Initialized [`NSIndexSet`](../nsindexset.md) object with `index`.

## See Also

### Creating Index Sets

- [`init(indexesIn:)`](init(indexesin_)~ff6511.md) — Initializes an allocated [`NSIndexSet`](../nsindexset.md) object with an index range.
- [`init(indexSet:)`](init(indexset_)~97a5f3.md) — Initializes an allocated [`NSIndexSet`](../nsindexset.md) object with an index set.
