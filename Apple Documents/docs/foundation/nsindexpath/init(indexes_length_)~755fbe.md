---
title: "init(indexes:length:)"
path: /documentation/foundation/nsindexpath/init(indexes:length:)
url: https://developer.apple.com/documentation/foundation/nsindexpath/init(indexes:length:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(indexes:length:)

*Initializer*

Initializes an index path with the given nodes and length.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(indexes: UnsafePointer<Int>?, length: Int)
```

## Parameters

- `indexes`: Array of indexes to make up the index path.
- `length`: Number of nodes to include in the index path.

## Return Value

Initialized [`NSIndexPath`](../nsindexpath.md) object with `indexes` up to `length`.

## Discussion

This method is a designated initializer of [`NSIndexPath`](../nsindexpath.md).

## See Also

### Creating and Initializing Index Paths

- [`init(index:)`](init(index_)~acb784.md) — Initializes an index path with a single node.
