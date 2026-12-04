---
title: "disableActions()"
path: /documentation/quartzcore/catransaction/disableactions()
url: https://developer.apple.com/documentation/quartzcore/catransaction/disableactions()
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# disableActions()

*Type Method*

Returns whether actions triggered as a result of property changes made within this transaction group are suppressed.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class func disableActions() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if actions are disabled.

## Discussion

This is a convenience method that returns the `boolValue` for the [`value(forKey:)`](value(forkey_)~1e7783.md) value returned by the  [`kCATransactionDisableActions`](../kcatransactiondisableactions.md) key.

## See Also

### Temporarily Disabling Property Animations

- [`setDisableActions(_:)`](setdisableactions(__)~b1dbc5.md) — Sets whether actions triggered as a result of property changes made within this transaction group are suppressed.
