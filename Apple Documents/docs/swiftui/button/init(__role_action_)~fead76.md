---
title: "init(_:role:action:)"
path: /documentation/swiftui/button/init(_:role:action:)
url: https://developer.apple.com/documentation/swiftui/button/init(_:role:action:)
kind: init
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(_:role:action:)

*Initializer*

Creates a button with a specified role that generates its label from a localized string resource.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@preconcurrency @export(implementation) nonisolated init(_ titleResource: LocalizedStringResource, role: ButtonRole?, action: @escaping @MainActor () -> Void)
```

## Parameters

- `titleResource`: Text resource for the button’s localized title, that describes the purpose of the button’s `action`.
- `role`: An optional semantic role describing the button. A value of `nil` means that the button doesn’t have an assigned role.
- `action`: The action to perform when the user triggers the button.

## Discussion

This initializer creates a [`Text`](../text.md) view on your behalf. See [`Text`](../text.md) for more information about localizing strings.

## See Also

### Creating a button with a role

- [`init(role:action:label:)`](init(role_action_label_)~13bbb8.md) — Creates a button with a specified role that displays a custom label.
- [`init(_:image:role:action:)`](init(__image_role_action_)~22c58a.md) — Creates a button with a specified role that generates its label from a localized string resource and an image resource.
- [`init(_:systemImage:role:action:)`](init(__systemimage_role_action_)~d204d0.md) — Creates a button with a specified role that generates its label from a localized string key and a system image.
