---
title: "accessibilityDecrement()"
path: /documentation/objectivec/nsobject-swift.class/accessibilitydecrement()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/accessibilitydecrement()
kind: method
module: Objective-C Runtime
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, tvOS, visionOS 1.0+"
---

# accessibilityDecrement()

*Instance Method*

Tells the accessibility element to decrement the value of its content.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, tvOS, visionOS 1.0+

```swift
@MainActor func accessibilityDecrement()
```

## Discussion

If your element has the [`adjustable`](../../uikit/uiaccessibilitytraits/adjustable.md) trait, you must implement this method. Use this method to decrement the value of the element. For example, a [`UISlider`](../../uikit/uislider.md) object uses this method to decrement its value by an appropriate amount.

## See Also

### Performing an action

- [`accessibilityActivate()`](accessibilityactivate().md) — Tells the element to activate itself and report the success or failure of the operation.
- [`accessibilityIncrement()`](accessibilityincrement().md) — Tells the accessibility element to increment the value of its content.
- [`accessibilityScroll(_:)`](accessibilityscroll(__)~d6e49f.md) — Scrolls screen content in an application-specific way and returns the success or failure of the action.
- [`accessibilityPerformEscape()`](accessibilityperformescape().md) — Dismisses a modal view and returns the success or failure of the action.
- [`accessibilityPerformMagicTap()`](accessibilityperformmagictap().md) — Performs a salient action.
