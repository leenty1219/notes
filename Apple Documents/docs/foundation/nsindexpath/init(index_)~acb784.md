---
title: "init(index:)"
path: /documentation/foundation/nsindexpath/init(index:)
url: https://developer.apple.com/documentation/foundation/nsindexpath/init(index:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(index:)

*Initializer*

Initializes an index path with a single node.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(index: Int)
```

## Parameters

- `index`: Index of the item in node 0 to point to.

## Return Value

Initialized [`NSIndexPath`](../nsindexpath.md) object representing a one-node index path with `index`.

## See Also

### Creating and Initializing Index Paths

- [`init(indexes:length:)`](init(indexes_length_)~755fbe.md) — Initializes an index path with the given nodes and length.
