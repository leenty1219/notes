---
title: "inferMoves"
path: /documentation/foundation/nsorderedcollectiondifferencecalculationoptions/infermoves
url: https://developer.apple.com/documentation/foundation/nsorderedcollectiondifferencecalculationoptions/infermoves
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# inferMoves

*Type Property*

An option that identifies insertions or removals as moves.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static var inferMoves: NSOrderedCollectionDifferenceCalculationOptions { get }
```

## Discussion

When you use the option to infer moves, the difference calculation adds an associated index to change objects to indicate the original positions of the objects.

## See Also

### Difference Calculation Options

- [`omitInsertedObjects`](omitinsertedobjects.md) — An option that indicates that the difference should omit references to the insertions.
- [`omitRemovedObjects`](omitremovedobjects.md) — An option that indicates that the difference should omit references to the removals.
