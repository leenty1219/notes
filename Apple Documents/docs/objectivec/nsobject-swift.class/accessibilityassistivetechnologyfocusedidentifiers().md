---
title: "accessibilityAssistiveTechnologyFocusedIdentifiers()"
path: /documentation/objectivec/nsobject-swift.class/accessibilityassistivetechnologyfocusedidentifiers()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/accessibilityassistivetechnologyfocusedidentifiers()
kind: method
module: Objective-C Runtime
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+"
---

# accessibilityAssistiveTechnologyFocusedIdentifiers()

*Instance Method*

Returns a set of identifier keys indicating which assistive app has focus on the accessibility element.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+

```swift
@MainActor func accessibilityAssistiveTechnologyFocusedIdentifiers() -> Set<UIAccessibility.AssistiveTechnologyIdentifier>?
```

## See Also

### Getting focus information

- [`accessibilityElementDidBecomeFocused()`](accessibilityelementdidbecomefocused().md) — Sent after an assistive technology has set its virtual focus on the accessibility element.
- [`accessibilityElementDidLoseFocus()`](accessibilityelementdidlosefocus().md) — Sent after an assistive technology has removed its virtual focus from an accessibility element.
- [`accessibilityElementIsFocused()`](accessibilityelementisfocused().md) — Returns a Boolean value indicating whether an assistive technology is focused on the accessibility element.
