---
title: "init(role:action:label:)"
path: /documentation/swiftui/button/init(role:action:label:)
url: https://developer.apple.com/documentation/swiftui/button/init(role:action:label:)
kind: init
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(role:action:label:)

*Initializer*

Creates a button with a specified role that displays a custom label.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@preconcurrency nonisolated init(role: ButtonRole?, action: @escaping @MainActor () -> Void, @ContentBuilder label: () -> Label)
```

## Parameters

- `role`: An optional semantic role that describes the button. A value of `nil` means that the button doesn’t have an assigned role.
- `action`: The action to perform when the user interacts with the button.
- `label`: A view that describes the purpose of the button’s `action`.

## See Also

### Creating a button with a role

- [`init(_:role:action:)`](init(__role_action_)~fead76.md) — Creates a button with a specified role that generates its label from a localized string resource.
- [`init(_:image:role:action:)`](init(__image_role_action_)~22c58a.md) — Creates a button with a specified role that generates its label from a localized string resource and an image resource.
- [`init(_:systemImage:role:action:)`](init(__systemimage_role_action_)~d204d0.md) — Creates a button with a specified role that generates its label from a localized string key and a system image.
