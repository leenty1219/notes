---
title: "accessibilityPerformMagicTap()"
path: /documentation/objectivec/nsobject-swift.class/accessibilityperformmagictap()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/accessibilityperformmagictap()
kind: method
module: Objective-C Runtime
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS, visionOS 1.0+"
---

# accessibilityPerformMagicTap()

*Instance Method*

Performs a salient action.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS, visionOS 1.0+

```swift
@MainActor func accessibilityPerformMagicTap() -> Bool
```

## Return Value

[`YES`](../yes.md) if the magic tap action succeeds; otherwise, [`NO`](../no.md). By default, this method returns [`NO`](../no.md).

## Discussion

The exact action performed by this method depends your app, typically toggling the most important state of the app. For example, in the Phone app it answers and ends phone calls, in the Music app it plays and pauses playback, in the Clock app it starts and stops a timer, and in the Camera app it takes a picture.

## See Also

### Performing an action

- [`accessibilityActivate()`](accessibilityactivate().md) — Tells the element to activate itself and report the success or failure of the operation.
- [`accessibilityIncrement()`](accessibilityincrement().md) — Tells the accessibility element to increment the value of its content.
- [`accessibilityDecrement()`](accessibilitydecrement().md) — Tells the accessibility element to decrement the value of its content.
- [`accessibilityScroll(_:)`](accessibilityscroll(__)~d6e49f.md) — Scrolls screen content in an application-specific way and returns the success or failure of the action.
- [`accessibilityPerformEscape()`](accessibilityperformescape().md) — Dismisses a modal view and returns the success or failure of the action.
