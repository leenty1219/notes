---
title: "sideBySideButtons(title:message:primaryButton:secondaryButton:)"
path: /documentation/swiftui/alert/sidebysidebuttons(title:message:primarybutton:secondarybutton:)
url: https://developer.apple.com/documentation/swiftui/alert/sidebysidebuttons(title:message:primarybutton:secondarybutton:)
kind: method
module: SwiftUI
platforms: "watchOS 6.0+ (deprecated 27.2)"
---

# sideBySideButtons(title:message:primaryButton:secondaryButton:)

*Type Method*

Creates a side by side button alert.

**Availability:** watchOS 6.0+ (deprecated 27.2)

```swift
static func sideBySideButtons(title: Text, message: Text? = nil, primaryButton: Alert.Button, secondaryButton: Alert.Button) -> Alert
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
- [`init(title:message:primaryButton:secondaryButton:)`](init(title_message_primarybutton_secondarybutton_)~fc732b.md) — Creates an alert with two buttons. *(deprecated)*
