---
title: "setAnimationDuration(_:)"
path: /documentation/quartzcore/catransaction/setanimationduration(_:)
url: https://developer.apple.com/documentation/quartzcore/catransaction/setanimationduration(_:)
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# setAnimationDuration(_:)

*Type Method*

Sets the animation duration used by all animations within this transaction group.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class func setAnimationDuration(_ dur: CFTimeInterval)
```

## Parameters

- `dur`: An interval of time used as the duration.

## Discussion

You can also set the animation duration for a specific transaction object by calling the [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) method of that object and specifying the [`kCATransactionAnimationDuration`](../kcatransactionanimationduration.md) key.

## See Also

### Overriding Animation Duration and Timing

- [`animationDuration()`](animationduration().md) — Returns the animation duration used by all animations within this transaction group.
- [`animationTimingFunction()`](animationtimingfunction().md) — Returns the timing function used for all animations within this transaction group.
- [`setAnimationTimingFunction(_:)`](setanimationtimingfunction(__)~8e1797.md) — Sets the timing function used for all animations within this transaction group.
