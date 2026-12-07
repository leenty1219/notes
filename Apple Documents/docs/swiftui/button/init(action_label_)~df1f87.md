---
title: "init(action:label:)"
path: /documentation/swiftui/button/init(action:label:)
url: https://developer.apple.com/documentation/swiftui/button/init(action:label:)
kind: init
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(action:label:)

*Initializer*

Creates a button that displays a custom label.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@preconcurrency nonisolated init(action: @escaping @MainActor () -> Void, @ContentBuilder label: () -> Label)
```

## Parameters

- `action`: The action to perform when the user triggers the button.
- `label`: A view that describes the purpose of the button’s `action`.

## See Also

### Creating a button

- [`init(_:action:)`](init(__action_)~71ca05.md) — Creates a button that generates its label from a localized string resource.
- [`init(_:image:action:)`](init(__image_action_)~cc1ba2.md) — Creates a button that generates its label from a localized string resource and image resource.
- [`init(_:systemImage:action:)`](init(__systemimage_action_)~ab1f18.md) — Creates a button that generates its label from a localized string key and system image name.
