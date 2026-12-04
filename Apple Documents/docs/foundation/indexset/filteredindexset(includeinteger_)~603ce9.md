---
title: "filteredIndexSet(includeInteger:)"
path: /documentation/foundation/indexset/filteredindexset(includeinteger:)
url: https://developer.apple.com/documentation/foundation/indexset/filteredindexset(includeinteger:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# filteredIndexSet(includeInteger:)

*Instance Method*

Returns an IndexSet filtered according to the result of `includeInteger`.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func filteredIndexSet(includeInteger: (IndexSet.Element) throws -> Bool) rethrows -> IndexSet
```

## Parameters

- `includeInteger`: The predicate which decides if an integer will be included in the result or not.

## See Also

### Selecting Elements

- [`filteredIndexSet(in:includeInteger:)`](filteredindexset(in_includeinteger_)-6cdvc~ed5aef.md) — Returns an IndexSet filtered according to the result of `includeInteger`.
- [`filteredIndexSet(in:includeInteger:)`](filteredindexset(in_includeinteger_)-9dn86~d6d607.md) — Returns an IndexSet filtered according to the result of `includeInteger`.
