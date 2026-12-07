---
title: "shuffled(using:)"
path: /documentation/foundation/nsarray/shuffled(using:)
url: https://developer.apple.com/documentation/foundation/nsarray/shuffled(using:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+"
---

# shuffled(using:)

*Instance Method*

Returns a new array that lists this array’s elements in a random order, using the specified random source.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+

```swift
func shuffled(using randomSource: GKRandomSource) -> [Any]
```

## Parameters

- `randomSource`: A GameplayKit random source object.

## Return Value

A new array that lists this array’s elements in a random order.

## Discussion

Use the `randomSource` parameter to influence the random shuffling. For example, to reproduce a series of shuffles for testing, you can create a [`GKARC4RandomSource`](../../gameplaykit/gkarc4randomsource.md) object using the [`seed`](../../gameplaykit/gkarc4randomsource/seed.md) value of a previously used random source.

This method is equivalent to the [`GKRandomSource`](../../gameplaykit/gkrandomsource.md) method [`arrayByShufflingObjects(in:)`](../../gameplaykit/gkrandomsource/arraybyshufflingobjects(in_)~506618.md), but as an [`NSArray`](../nsarray.md) method it preserves generic type parameters.

## See Also

### Randomly Shuffling an Array

- [`shuffled()`](shuffled().md) — Returns a new array that lists this array’s elements in a random order.
