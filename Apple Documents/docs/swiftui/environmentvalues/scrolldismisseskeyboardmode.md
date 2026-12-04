---
title: "scrollDismissesKeyboardMode"
path: /documentation/swiftui/environmentvalues/scrolldismisseskeyboardmode
url: https://developer.apple.com/documentation/swiftui/environmentvalues/scrolldismisseskeyboardmode
kind: property
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, watchOS 9.0+"
---

# scrollDismissesKeyboardMode

*Instance Property*

The way that scrollable content interacts with the software keyboard.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, watchOS 9.0+

```swift
var scrollDismissesKeyboardMode: ScrollDismissesKeyboardMode { get set }
```

## Discussion

The default value is [`automatic`](../scrolldismisseskeyboardmode/automatic.md). Use the [`scrollDismissesKeyboard(_:)`](../view/scrolldismisseskeyboard(__)~b7c086.md) modifier to configure this property.

## See Also

### Interacting with a software keyboard

- [`scrollDismissesKeyboard(_:)`](../view/scrolldismisseskeyboard(__)~b7c086.md) — Configures the behavior in which scrollable content interacts with the software keyboard.
- [`ScrollDismissesKeyboardMode`](../scrolldismisseskeyboardmode.md) — The ways that scrollable content can interact with the software keyboard.
