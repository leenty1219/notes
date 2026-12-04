---
title: "init(label:description:actions:)"
path: /documentation/swiftui/contentunavailableview/init(label:description:actions:)
url: https://developer.apple.com/documentation/swiftui/contentunavailableview/init(label:description:actions:)
kind: init
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# init(label:description:actions:)

*Initializer*

Creates an interface, consisting of a label and additional content, that you display when the content of your app is unavailable to users.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
nonisolated init(@ContentBuilder label: () -> Label, @ContentBuilder description: () -> Description = { EmptyView() }, @ContentBuilder actions: () -> Actions = { EmptyView() })
```

## Parameters

- `label`: The label that describes the view.
- `description`: The view that describes the interface.
- `actions`: The content of the interface actions.

## See Also

### Creating an unavailable view

- [`init(_:image:description:)`](init(__image_description_)~e83ecb.md) — Creates an interface, consisting of a title generated from a localized string resource, an image and additional content, that you display when the content of your app is unavailable to users.
- [`init(_:systemImage:description:)`](init(__systemimage_description_)~71352d.md) — Creates an interface, consisting of a title generated from a localized string resource, a system icon image and additional content, that you display when the content of your app is unavailable to users.
