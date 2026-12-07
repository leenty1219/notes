---
title: "appending(_:)"
path: /documentation/foundation/indexpath/appending(_:)-174v0
url: https://developer.apple.com/documentation/foundation/indexpath/appending(_:)-174v0
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# appending(_:)

*Instance Method*

Returns a new index path containing the elements of this one plus an array of additional elements.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func appending(_ other: Array<IndexPath.Element>) -> IndexPath
```

## See Also

### Selecting Nodes

- [`append(_:)`](append(__)-6dxrh~5ff827.md) — Appends the nodes of another index path to this one.
- [`append(_:)`](append(__)-6vsd5~1cbf09.md) — Appends an array of elements to this index path as additional nodes.
- [`append(_:)`](append(__)-7qv6f~5a4ff7.md) — Appends a single element to this index path as a new node.
- [`appending(_:)`](appending(__)-93eco~d81926.md) — Returns a new index path containing the elements of this one plus the given element.
- [`appending(_:)`](appending(__)-53tcl~50dc76.md) — Returns a new index path containing the elements of this one plus those of another index path.
- [`compare(_:)`](compare(__)~fdc881.md) — Compares this index path to another in depth-first traversal order.
- [`dropLast()`](droplast().md) — Return a new index path containing all but the last element.
- [`index(after:)`](index(after_)~976478.md) — Returns the index that follows the given index.
- [`index(before:)`](index(before_)~ee7e99.md) — Returns the index that precedes the given index.
- [`makeIterator()`](makeiterator().md) — Returns an iterator over the nodes of the index path.
