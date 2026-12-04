---
title: "destructive(_:action:)"
path: /documentation/swiftui/alert/button/destructive(_:action:)
url: https://developer.apple.com/documentation/swiftui/alert/button/destructive(_:action:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 6.0+ (deprecated 27.2)"
---

# destructive(_:action:)

*Type Method*

Creates an alert button with a style that indicates a destructive action.

**Availability:** iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 6.0+ (deprecated 27.2)

```swift
static func destructive(_ label: Text, action: (() -> Void)? = {}) -> Alert.Button
```

## Parameters

- `label`: The text to display on the button.
- `action`: A closure to execute when the user taps or presses the button.

## Return Value

An alert button that indicates a destructive action.

## See Also

### Getting a button

- [`default(_:action:)`](default(__action_)~e61c68.md) — Creates an alert button with the default style. *(deprecated)*
- [`cancel(_:)`](cancel(__)~b0fffa.md) — Creates an alert button that indicates cancellation, with a system-provided label. *(deprecated)*
- [`cancel(_:action:)`](cancel(__action_)~ba84d9.md) — Creates an alert button that indicates cancellation, with a custom label. *(deprecated)*
