---
title: "setAnimationTimingFunction(_:)"
path: /documentation/quartzcore/catransaction/setanimationtimingfunction(_:)
url: https://developer.apple.com/documentation/quartzcore/catransaction/setanimationtimingfunction(_:)
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# setAnimationTimingFunction(_:)

*Type Method*

Sets the timing function used for all animations within this transaction group.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class func setAnimationTimingFunction(_ function: CAMediaTimingFunction?)
```

## Parameters

- `function`: An instance of `CAMediaTimingFunction`.

## Discussion

This is a convenience method that sets the [`CAMediaTimingFunction`](../camediatimingfunction.md) for the [`value(forKey:)`](value(forkey_)~1e7783.md) value of  the  [`kCATransactionAnimationTimingFunction`](../kcatransactionanimationtimingfunction.md) key.

## See Also

### Overriding Animation Duration and Timing

- [`animationDuration()`](animationduration().md) — Returns the animation duration used by all animations within this transaction group.
- [`setAnimationDuration(_:)`](setanimationduration(__)~23f972.md) — Sets the animation duration used by all animations within this transaction group.
- [`animationTimingFunction()`](animationtimingfunction().md) — Returns the timing function used for all animations within this transaction group.
