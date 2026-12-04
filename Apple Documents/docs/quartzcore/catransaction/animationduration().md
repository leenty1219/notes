---
title: "animationDuration()"
path: /documentation/quartzcore/catransaction/animationduration()
url: https://developer.apple.com/documentation/quartzcore/catransaction/animationduration()
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# animationDuration()

*Type Method*

Returns the animation duration used by all animations within this transaction group.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class func animationDuration() -> CFTimeInterval
```

## Return Value

An interval of time used as the duration.

## Discussion

You can retrieve the animation duration for a specific transaction by calling the [`value(forKey:)`](value(forkey_)~1e7783.md) method of the transaction object and asking for the [`kCATransactionAnimationDuration`](../kcatransactionanimationduration.md) key.

## See Also

### Overriding Animation Duration and Timing

- [`setAnimationDuration(_:)`](setanimationduration(__)~23f972.md) — Sets the animation duration used by all animations within this transaction group.
- [`animationTimingFunction()`](animationtimingfunction().md) — Returns the timing function used for all animations within this transaction group.
- [`setAnimationTimingFunction(_:)`](setanimationtimingfunction(__)~8e1797.md) — Sets the timing function used for all animations within this transaction group.
