---
title: "distantFuture"
path: /documentation/dispatch/dispatchtime/distantfuture
url: https://developer.apple.com/documentation/dispatch/dispatchtime/distantfuture
kind: property
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# distantFuture

*Type Property*

A time in the distant future.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static let distantFuture: DispatchTime
```

## Discussion

You can pass this value to methods that schedule work to have the system wait indefinitely for a particular event to occur or condition to be met.

## See Also

### Getting Well-Known Times

- [`now()`](now().md) — Returns the current time.
