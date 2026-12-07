---
title: "filteredIndexSet(in:includeInteger:)"
path: /documentation/foundation/indexset/filteredindexset(in:includeinteger:)-9dn86
url: https://developer.apple.com/documentation/foundation/indexset/filteredindexset(in:includeinteger:)-9dn86
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# filteredIndexSet(in:includeInteger:)

*Instance Method*

Returns an IndexSet filtered according to the result of `includeInteger`.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func filteredIndexSet(in range: ClosedRange<IndexSet.Element>, includeInteger: (IndexSet.Element) throws -> Bool) rethrows -> IndexSet
```

## Parameters

- `range`: A range of integers. For each integer in the range that intersects the integers in the IndexSet, then the `includeInteger` predicate will be invoked.
- `includeInteger`: The predicate which decides if an integer will be included in the result or not.

## See Also

### Selecting Elements

- [`filteredIndexSet(in:includeInteger:)`](filteredindexset(in_includeinteger_)-6cdvc~ed5aef.md) — Returns an IndexSet filtered according to the result of `includeInteger`.
- [`filteredIndexSet(includeInteger:)`](filteredindexset(includeinteger_)~603ce9.md) — Returns an IndexSet filtered according to the result of `includeInteger`.
