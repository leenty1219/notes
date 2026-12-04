---
title: "accessibilityActivate()"
path: /documentation/objectivec/nsobject-swift.class/accessibilityactivate()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/accessibilityactivate()
kind: method
module: Objective-C Runtime
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS, visionOS 1.0+"
---

# accessibilityActivate()

*Instance Method*

Tells the element to activate itself and report the success or failure of the operation.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS, visionOS 1.0+

```swift
@MainActor func accessibilityActivate() -> Bool
```

## Return Value

[`YES`](../yes.md) if the element was activated or [`NO`](../no.md) if it was not.

## Discussion

You can use this method to make complex controls more readily accessible to users. The accessibility system calls this method when a VoiceOver user double taps the selected element. Your implementation of this method should activate the element and perform whatever other tasks it deems appropriate. For example, you might use the method to activate a control that requires a complex gesture and would be difficult for VoiceOver users to perform, possibly because the gesture has a different meaning when VoiceOver is running.

After performing any tasks, return an appropriate Boolean value to indicate success or failure.

## See Also

### Performing an action

- [`accessibilityIncrement()`](accessibilityincrement().md) — Tells the accessibility element to increment the value of its content.
- [`accessibilityDecrement()`](accessibilitydecrement().md) — Tells the accessibility element to decrement the value of its content.
- [`accessibilityScroll(_:)`](accessibilityscroll(__)~d6e49f.md) — Scrolls screen content in an application-specific way and returns the success or failure of the action.
- [`accessibilityPerformEscape()`](accessibilityperformescape().md) — Dismisses a modal view and returns the success or failure of the action.
- [`accessibilityPerformMagicTap()`](accessibilityperformmagictap().md) — Performs a salient action.
