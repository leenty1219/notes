---
title: "init(_:image:action:)"
path: /documentation/swiftui/button/init(_:image:action:)
url: https://developer.apple.com/documentation/swiftui/button/init(_:image:action:)
kind: init
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# init(_:image:action:)

*Initializer*

Creates a button that generates its label from a localized string resource and image resource.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
@preconcurrency @export(implementation) nonisolated init(_ titleResource: LocalizedStringResource, image: ImageResource, action: @escaping @MainActor () -> Void)
```

## Parameters

- `titleResource`: Text resource for the button’s localized title, that describes the purpose of the button’s `action`.
- `image`: The image resource to lookup.
- `action`: The action to perform when the user triggers the button.

## Discussion

This initializer creates a [`Label`](../label.md) view on your behalf. See [`Text`](../text.md) for more information about localizing strings.

## See Also

### Creating a button

- [`init(action:label:)`](init(action_label_)~df1f87.md) — Creates a button that displays a custom label.
- [`init(_:action:)`](init(__action_)~71ca05.md) — Creates a button that generates its label from a localized string resource.
- [`init(_:systemImage:action:)`](init(__systemimage_action_)~ab1f18.md) — Creates a button that generates its label from a localized string key and system image name.
