---
title: "init(title:message:primaryButton:secondaryButton:)"
path: /documentation/swiftui/alert/init(title:message:primarybutton:secondarybutton:)
url: https://developer.apple.com/documentation/swiftui/alert/init(title:message:primarybutton:secondarybutton:)
kind: init
module: SwiftUI
platforms: "iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 6.0+ (deprecated 27.2)"
---

# init(title:message:primaryButton:secondaryButton:)

*Initializer*

Creates an alert with two buttons.

**Availability:** iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 6.0+ (deprecated 27.2)

```swift
init(title: Text, message: Text? = nil, primaryButton: Alert.Button, secondaryButton: Alert.Button)
```

## Parameters

- `title`: The title of the alert.
- `message`: The message to display in the body of the alert.
- `primaryButton`: The first button to show in the alert.
- `secondaryButton`: The second button to show in the alert.

## Discussion

The system determines the visual ordering of the buttons.

## See Also

### Creating an alert

- [`init(title:message:dismissButton:)`](init(title_message_dismissbutton_)~e6b47a.md) — Creates an alert with one button. *(deprecated)*
- [`sideBySideButtons(title:message:primaryButton:secondaryButton:)`](sidebysidebuttons(title_message_primarybutton_secondarybutton_)~7bfd70.md) — Creates a side by side button alert. *(deprecated)*
