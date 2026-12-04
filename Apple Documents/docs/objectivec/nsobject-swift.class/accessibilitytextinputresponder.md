---
title: "accessibilityTextInputResponder"
path: /documentation/objectivec/nsobject-swift.class/accessibilitytextinputresponder
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/accessibilitytextinputresponder
kind: property
module: Objective-C Runtime
platforms: "iOS 18.1+, iPadOS 18.1+, Mac Catalyst 18.1+, visionOS 2.1+"
---

# accessibilityTextInputResponder

*Instance Property*

The object that handles text input calls for this accessibility element.

**Availability:** iOS 18.1+, iPadOS 18.1+, Mac Catalyst 18.1+, visionOS 2.1+

```swift
@MainActor weak var accessibilityTextInputResponder: (any UITextInput)? { get set }
```

## Discussion

If your accessibility element represents a view that supports text operations using the [`UITextInput`](../../uikit/uitextinput.md) protocol, use this property to forward `UITextInput` calls to your backing view.
