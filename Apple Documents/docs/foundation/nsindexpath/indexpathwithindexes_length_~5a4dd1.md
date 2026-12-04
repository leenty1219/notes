---
title: "indexPathWithIndexes:length:"
path: /documentation/foundation/nsindexpath/indexpathwithindexes:length:
url: https://developer.apple.com/documentation/foundation/nsindexpath/indexpathwithindexes:length:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# indexPathWithIndexes:length:

*Type Method*

Creates an index path with one or more nodes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) indexPathWithIndexes:(const NSUInteger[]) indexes length:(NSUInteger) length;
```

## Parameters

- `indexes`: Array of indexes to make up the index path.
- `length`: Number of nodes to include in the index path.

## Return Value

Index path with `indexes` up to `length`.

## See Also

### Creating and Initializing Index Paths

- [`indexPathWithIndex:`](indexpathwithindex_~6bbf44.md) — Creates a one-node index path.
- [`init(index:)`](init(index_)~acb784.md) — Initializes an index path with a single node.
- [`init(indexes:length:)`](init(indexes_length_)~755fbe.md) — Initializes an index path with the given nodes and length.
