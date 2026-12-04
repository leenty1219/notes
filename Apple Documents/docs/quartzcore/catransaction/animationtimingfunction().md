---
title: "animationTimingFunction()"
path: /documentation/quartzcore/catransaction/animationtimingfunction()
url: https://developer.apple.com/documentation/quartzcore/catransaction/animationtimingfunction()
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# animationTimingFunction()

*Type Method*

Returns the timing function used for all animations within this transaction group.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class func animationTimingFunction() -> CAMediaTimingFunction?
```

## Return Value

An instance of `CAMediaTimingFunction`.

## Discussion

This is a convenience method that returns the [`CAMediaTimingFunction`](../camediatimingfunction.md) for the [`value(forKey:)`](value(forkey_)~1e7783.md) value returned by the  [`kCATransactionAnimationTimingFunction`](../kcatransactionanimationtimingfunction.md) key.

## See Also

### Overriding Animation Duration and Timing

- [`animationDuration()`](animationduration().md) — Returns the animation duration used by all animations within this transaction group.
- [`setAnimationDuration(_:)`](setanimationduration(__)~23f972.md) — Sets the animation duration used by all animations within this transaction group.
- [`setAnimationTimingFunction(_:)`](setanimationtimingfunction(__)~8e1797.md) — Sets the timing function used for all animations within this transaction group.
