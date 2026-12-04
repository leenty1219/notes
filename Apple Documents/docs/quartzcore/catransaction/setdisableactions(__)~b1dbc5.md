---
title: "setDisableActions(_:)"
path: /documentation/quartzcore/catransaction/setdisableactions(_:)
url: https://developer.apple.com/documentation/quartzcore/catransaction/setdisableactions(_:)
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# setDisableActions(_:)

*Type Method*

Sets whether actions triggered as a result of property changes made within this transaction group are suppressed.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class func setDisableActions(_ flag: Bool)
```

## Parameters

- `flag`: [`true`](../../swift/true.md), if actions should be disabled.

## Discussion

This is a convenience method that invokes [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) with an `NSNumber` containing a [`true`](../../swift/true.md) for the  [`kCATransactionDisableActions`](../kcatransactiondisableactions.md) key.

## See Also

### Temporarily Disabling Property Animations

- [`disableActions()`](disableactions().md) — Returns whether actions triggered as a result of property changes made within this transaction group are suppressed.
