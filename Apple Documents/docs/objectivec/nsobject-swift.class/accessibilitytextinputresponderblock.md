---
title: "accessibilityTextInputResponderBlock"
path: /documentation/objectivec/nsobject-swift.class/accessibilitytextinputresponderblock
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/accessibilitytextinputresponderblock
kind: property
module: Objective-C Runtime
platforms: "iOS 18.1+, iPadOS 18.1+, Mac Catalyst 18.1+, visionOS 2.1+"
---

# accessibilityTextInputResponderBlock

*Instance Property*

The block to use to handle text input calls to a backing view.

**Availability:** iOS 18.1+, iPadOS 18.1+, Mac Catalyst 18.1+, visionOS 2.1+

```swift
@MainActor var accessibilityTextInputResponderBlock: AXUITextInputReturnBlock? { get set }
```

## Discussion

If your accessibility element represents a view that supports text operations using the [`UITextInput`](../../uikit/uitextinput.md) protocol, use this property to forward `UITextInput` calls to your backing view.
