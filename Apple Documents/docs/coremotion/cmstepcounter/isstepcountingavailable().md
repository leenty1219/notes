---
title: "isStepCountingAvailable()"
path: /documentation/coremotion/cmstepcounter/isstepcountingavailable()
url: https://developer.apple.com/documentation/coremotion/cmstepcounter/isstepcountingavailable()
kind: method
module: Core Motion
platforms: "iOS 7.0+ (deprecated 8.0), iPadOS 7.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), visionOS 1.0+ (deprecated 1.0)"
---

# isStepCountingAvailable()

*Type Method*

Returns a Boolean indicating whether step-counting support is available on the current device.

**Availability:** iOS 7.0+ (deprecated 8.0), iPadOS 7.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), visionOS 1.0+ (deprecated 1.0)

```swift
class func isStepCountingAvailable() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if step-counting support is available or [`false`](../../swift/false.md) if it is not.

## Discussion

Step-counting support is not available on all iOS devices. Use this method to determine if support is available on the current device.
