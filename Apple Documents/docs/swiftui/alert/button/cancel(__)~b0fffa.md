---
title: "cancel(_:)"
path: /documentation/swiftui/alert/button/cancel(_:)
url: https://developer.apple.com/documentation/swiftui/alert/button/cancel(_:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 6.0+ (deprecated 27.2)"
---

# cancel(_:)

*Type Method*

Creates an alert button that indicates cancellation, with a system-provided label.

**Availability:** iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 6.0+ (deprecated 27.2)

```swift
static func cancel(_ action: (() -> Void)? = {}) -> Alert.Button
```

## Parameters

- `action`: A closure to execute when the user taps or presses the button.

## Return Value

An alert button that indicates cancellation.

## Discussion

The system automatically chooses locale-appropriate text for the button’s label.

## See Also

### Getting a button

- [`default(_:action:)`](default(__action_)~e61c68.md) — Creates an alert button with the default style. *(deprecated)*
- [`cancel(_:action:)`](cancel(__action_)~ba84d9.md) — Creates an alert button that indicates cancellation, with a custom label. *(deprecated)*
- [`destructive(_:action:)`](destructive(__action_)~ecee18.md) — Creates an alert button with a style that indicates a destructive action. *(deprecated)*
