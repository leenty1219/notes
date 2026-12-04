---
title: "IndexPath.Indices"
path: /documentation/foundation/indexpath/indices
url: https://developer.apple.com/documentation/foundation/indexpath/indices
kind: typealias
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# IndexPath.Indices

*Type Alias*

A type that represents a group of nodes in an index path.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
typealias Indices = DefaultIndices<IndexPath>
```

## See Also

### Manipulating Indexes

- [`IndexPath.Index`](index.md) — A type that points to a particular node in an index path, similar to an array index.
- [`startIndex`](startindex.md) — The index of the first node in the index path.
- [`endIndex`](endindex.md) — One past the index of the last node in the index path.
- [`index(after:)`](index(after_)~976478.md) — Returns the index that follows the given index.
- [`index(before:)`](index(before_)~ee7e99.md) — Returns the index that precedes the given index.
