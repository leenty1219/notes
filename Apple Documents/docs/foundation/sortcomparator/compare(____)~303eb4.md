---
title: "compare(_:_:)"
path: /documentation/foundation/sortcomparator/compare(_:_:)
url: https://developer.apple.com/documentation/foundation/sortcomparator/compare(_:_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# compare(_:_:)

*Instance Method*

Provides the relative ordering of two elements based on the sort order of the comparator.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func compare(_ lhs: Self.Compared, _ rhs: Self.Compared) -> ComparisonResult
```

## Parameters

- `lhs`: The first element to compare.
- `rhs`: The second element to compare.

## Return Value

The relative ordering between the two elements according to the sort order of the comparator.

## See Also

### Using a Comparator

- [`Compared`](compared.md) — A type that the sort comparator can compare.
