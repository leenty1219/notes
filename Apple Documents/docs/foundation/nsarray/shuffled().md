---
title: "shuffled()"
path: /documentation/foundation/nsarray/shuffled()
url: https://developer.apple.com/documentation/foundation/nsarray/shuffled()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+"
---

# shuffled()

*Instance Method*

Returns a new array that lists this array’s elements in a random order.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+

```swift
func shuffled() -> [Any]
```

## Return Value

A new array that lists this array’s elements in a random order.

## Discussion

Calling this method is equivalent to calling the [`shuffled(using:)`](shuffled(using_)~4090d6.md) method and passing the system [`sharedRandom()`](../../gameplaykit/gkrandomsource/sharedrandom().md) random source. To influence the random shuffling or to be able to deterministically reproduce a series of shuffles, create your own [`GKRandomSource`](../../gameplaykit/gkrandomsource.md) object.

## See Also

### Randomly Shuffling an Array

- [`shuffled(using:)`](shuffled(using_)~4090d6.md) — Returns a new array that lists this array’s elements in a random order, using the specified random source.
