---
title: "init(title:message:dismissButton:)"
path: /documentation/swiftui/alert/init(title:message:dismissbutton:)
url: https://developer.apple.com/documentation/swiftui/alert/init(title:message:dismissbutton:)
kind: init
module: SwiftUI
platforms: "iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 6.0+ (deprecated 27.2)"
---

# init(title:message:dismissButton:)

*Initializer*

Creates an alert with one button.

**Availability:** iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 6.0+ (deprecated 27.2)

```swift
init(title: Text, message: Text? = nil, dismissButton: Alert.Button? = nil)
```

## Parameters

- `title`: The title of the alert.
- `message`: The message to display in the body of the alert.
- `dismissButton`: The button that dismisses the alert.

## See Also

### Creating an alert

- [`init(title:message:primaryButton:secondaryButton:)`](init(title_message_primarybutton_secondarybutton_)~fc732b.md) — Creates an alert with two buttons. *(deprecated)*
- [`sideBySideButtons(title:message:primaryButton:secondaryButton:)`](sidebysidebuttons(title_message_primarybutton_secondarybutton_)~7bfd70.md) — Creates a side by side button alert. *(deprecated)*
