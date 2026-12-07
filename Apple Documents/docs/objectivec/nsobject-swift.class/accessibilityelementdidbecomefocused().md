---
title: "accessibilityElementDidBecomeFocused()"
path: /documentation/objectivec/nsobject-swift.class/accessibilityelementdidbecomefocused()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/accessibilityelementdidbecomefocused()
kind: method
module: Objective-C Runtime
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, tvOS, visionOS 1.0+"
---

# accessibilityElementDidBecomeFocused()

*Instance Method*

Sent after an assistive technology has set its virtual focus on the accessibility element.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, tvOS, visionOS 1.0+

```swift
@MainActor func accessibilityElementDidBecomeFocused()
```

## Discussion

Override `accessibilityElementDidBecomeFocused` if you need to know when an assistive technology has set its virtual focus on an accessibility element.

## See Also

### Getting focus information

- [`accessibilityElementDidLoseFocus()`](accessibilityelementdidlosefocus().md) — Sent after an assistive technology has removed its virtual focus from an accessibility element.
- [`accessibilityElementIsFocused()`](accessibilityelementisfocused().md) — Returns a Boolean value indicating whether an assistive technology is focused on the accessibility element.
- [`accessibilityAssistiveTechnologyFocusedIdentifiers()`](accessibilityassistivetechnologyfocusedidentifiers().md) — Returns a set of identifier keys indicating which assistive app has focus on the accessibility element.
