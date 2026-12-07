---
title: "indexPathWithIndex:"
path: /documentation/foundation/nsindexpath/indexpathwithindex:
url: https://developer.apple.com/documentation/foundation/nsindexpath/indexpathwithindex:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# indexPathWithIndex:

*Type Method*

Creates a one-node index path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) indexPathWithIndex:(NSUInteger) index;
```

## Parameters

- `index`: Index of the item in node 0 to point to.

## Return Value

One-node index path with `index`.

## See Also

### Related Documentation

- [Collections Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Collections/Collections.html#//apple_ref/doc/uid/10000034i)

### Creating and Initializing Index Paths

- [`indexPathWithIndexes:length:`](indexpathwithindexes_length_~5a4dd1.md) — Creates an index path with one or more nodes.
- [`init(index:)`](init(index_)~acb784.md) — Initializes an index path with a single node.
- [`init(indexes:length:)`](init(indexes_length_)~755fbe.md) — Initializes an index path with the given nodes and length.
