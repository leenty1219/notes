---
title: "cancel(_:action:)"
path: /documentation/swiftui/alert/button/cancel(_:action:)
url: https://developer.apple.com/documentation/swiftui/alert/button/cancel(_:action:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 6.0+ (deprecated 27.2)"
---

# cancel(_:action:)

*Type Method*

Creates an alert button that indicates cancellation, with a custom label.

**Availability:** iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 6.0+ (deprecated 27.2)

```swift
static func cancel(_ label: Text, action: (() -> Void)? = {}) -> Alert.Button
```

## Parameters

- `label`: The text to display on the button.
- `action`: A closure to execute when the user taps or presses the button.

## Return Value

An alert button that indicates cancellation.

## See Also

### Getting a button

- [`default(_:action:)`](default(__action_)~e61c68.md) — Creates an alert button with the default style. *(deprecated)*
- [`cancel(_:)`](cancel(__)~b0fffa.md) — Creates an alert button that indicates cancellation, with a system-provided label. *(deprecated)*
- [`destructive(_:action:)`](destructive(__action_)~ecee18.md) — Creates an alert button with a style that indicates a destructive action. *(deprecated)*
