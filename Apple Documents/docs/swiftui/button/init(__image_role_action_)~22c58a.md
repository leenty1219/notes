---
title: "init(_:image:role:action:)"
path: /documentation/swiftui/button/init(_:image:role:action:)
url: https://developer.apple.com/documentation/swiftui/button/init(_:image:role:action:)
kind: init
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# init(_:image:role:action:)

*Initializer*

Creates a button with a specified role that generates its label from a localized string resource and an image resource.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
@preconcurrency @export(implementation) nonisolated init(_ titleResource: LocalizedStringResource, image: ImageResource, role: ButtonRole?, action: @escaping @MainActor () -> Void)
```

## Parameters

- `titleResource`: Text resource for the button’s localized title, that describes the purpose of the button’s `action`.
- `image`: The image resource to lookup.
- `role`: An optional semantic role describing the button. A value of `nil` means that the button doesn’t have an assigned role.
- `action`: The action to perform when the user triggers the button.

## Discussion

This initializer creates a [`Label`](../label.md) view on your behalf. See [`Text`](../text.md) for more information about localizing strings.

## See Also

### Creating a button with a role

- [`init(role:action:label:)`](init(role_action_label_)~13bbb8.md) — Creates a button with a specified role that displays a custom label.
- [`init(_:role:action:)`](init(__role_action_)~fead76.md) — Creates a button with a specified role that generates its label from a localized string resource.
- [`init(_:systemImage:role:action:)`](init(__systemimage_role_action_)~d204d0.md) — Creates a button with a specified role that generates its label from a localized string key and a system image.
