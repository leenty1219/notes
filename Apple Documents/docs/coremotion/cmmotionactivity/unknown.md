---
title: "unknown"
path: /documentation/coremotion/cmmotionactivity/unknown
url: https://developer.apple.com/documentation/coremotion/cmmotionactivity/unknown
kind: property
module: Core Motion
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 15.0+, watchOS 2.0+"
---

# unknown

*Instance Property*

A Boolean indicating whether the type of motion is unknown.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 15.0+, watchOS 2.0+

```swift
var unknown: Bool { get }
```

## Discussion

This property is set to [`true`](../../swift/true.md) when there is no way to estimate the current type of motion. For example, this property might be [`true`](../../swift/true.md) if the device was turned on recently and not enough motion data had been gathered to determine the type of motion.

## See Also

### Getting the Type of Motion

- [`stationary`](stationary.md) — A Boolean indicating whether the device is stationary.
- [`walking`](walking.md) — A Boolean indicating whether the device is on a walking person.
- [`running`](running.md) — A Boolean indicating whether the device is on a running person.
- [`automotive`](automotive.md) — A Boolean indicating whether the device is in an automobile.
- [`cycling`](cycling.md) — A Boolean indicating whether the device is in a bicycle.
