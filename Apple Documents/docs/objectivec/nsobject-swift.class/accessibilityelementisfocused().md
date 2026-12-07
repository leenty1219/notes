---
title: "accessibilityElementIsFocused()"
path: /documentation/objectivec/nsobject-swift.class/accessibilityelementisfocused()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/accessibilityelementisfocused()
kind: method
module: Objective-C Runtime
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, tvOS, visionOS 1.0+"
---

# accessibilityElementIsFocused()

*Instance Method*

Returns a Boolean value indicating whether an assistive technology is focused on the accessibility element.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, tvOS, visionOS 1.0+

```swift
@MainActor func accessibilityElementIsFocused() -> Bool
```

## Return Value

[`YES`](../yes.md) if an assistive technology is virtually focused on the element; otherwise, [`NO`](../no.md).

## See Also

### Getting focus information

- [`accessibilityElementDidBecomeFocused()`](accessibilityelementdidbecomefocused().md) — Sent after an assistive technology has set its virtual focus on the accessibility element.
- [`accessibilityElementDidLoseFocus()`](accessibilityelementdidlosefocus().md) — Sent after an assistive technology has removed its virtual focus from an accessibility element.
- [`accessibilityAssistiveTechnologyFocusedIdentifiers()`](accessibilityassistivetechnologyfocusedidentifiers().md) — Returns a set of identifier keys indicating which assistive app has focus on the accessibility element.
