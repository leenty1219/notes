---
title: "init(_:action:)"
path: /documentation/swiftui/button/init(_:action:)
url: https://developer.apple.com/documentation/swiftui/button/init(_:action:)
kind: init
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(_:action:)

*Initializer*

Creates a button that generates its label from a localized string resource.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@preconcurrency @export(implementation) nonisolated init(_ titleResource: LocalizedStringResource, action: @escaping @MainActor () -> Void)
```

## Parameters

- `titleResource`: Text resource for the button’s localized title, that describes the purpose of the button’s `action`.
- `action`: The action to perform when the user triggers the button.

## Discussion

This initializer creates a [`Text`](../text.md) view on your behalf. See [`Text`](../text.md) for more information about localizing strings.

## See Also

### Creating a button

- [`init(action:label:)`](init(action_label_)~df1f87.md) — Creates a button that displays a custom label.
- [`init(_:image:action:)`](init(__image_action_)~cc1ba2.md) — Creates a button that generates its label from a localized string resource and image resource.
- [`init(_:systemImage:action:)`](init(__systemimage_action_)~ab1f18.md) — Creates a button that generates its label from a localized string key and system image name.
