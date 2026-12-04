---
title: "accessibilityElementDidLoseFocus()"
path: /documentation/objectivec/nsobject-swift.class/accessibilityelementdidlosefocus()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/accessibilityelementdidlosefocus()
kind: method
module: Objective-C Runtime
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, tvOS, visionOS 1.0+"
---

# accessibilityElementDidLoseFocus()

*Instance Method*

Sent after an assistive technology has removed its virtual focus from an accessibility element.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, tvOS, visionOS 1.0+

```swift
@MainActor func accessibilityElementDidLoseFocus()
```

## Discussion

Override `accessibilityElementDidLoseFocus` if you need to know when an assistive technology has removed its virtual focus from an accessibility element. Note that `accessibilityElementDidLoseFocus` is sent before [`accessibilityElementDidBecomeFocused()`](accessibilityelementdidbecomefocused().md).

## See Also

### Getting focus information

- [`accessibilityElementDidBecomeFocused()`](accessibilityelementdidbecomefocused().md) — Sent after an assistive technology has set its virtual focus on the accessibility element.
- [`accessibilityElementIsFocused()`](accessibilityelementisfocused().md) — Returns a Boolean value indicating whether an assistive technology is focused on the accessibility element.
- [`accessibilityAssistiveTechnologyFocusedIdentifiers()`](accessibilityassistivetechnologyfocusedidentifiers().md) — Returns a set of identifier keys indicating which assistive app has focus on the accessibility element.
