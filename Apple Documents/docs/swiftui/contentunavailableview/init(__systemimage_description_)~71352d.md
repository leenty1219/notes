---
title: "init(_:systemImage:description:)"
path: /documentation/swiftui/contentunavailableview/init(_:systemimage:description:)
url: https://developer.apple.com/documentation/swiftui/contentunavailableview/init(_:systemimage:description:)
kind: init
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# init(_:systemImage:description:)

*Initializer*

Creates an interface, consisting of a title generated from a localized string resource, a system icon image and additional content, that you display when the content of your app is unavailable to users.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
@export(implementation) nonisolated init(_ title: LocalizedStringResource, systemImage name: String, description: Text? = nil)
```

## Parameters

- `title`: A title generated from a localized string.
- `name`: The name of the system symbol image resource to lookup. Use the SF Symbols app to look up the names of system symbol images.
- `description`: The view that describes the interface.

## See Also

### Creating an unavailable view

- [`init(label:description:actions:)`](init(label_description_actions_)~edd83d.md) — Creates an interface, consisting of a label and additional content, that you display when the content of your app is unavailable to users.
- [`init(_:image:description:)`](init(__image_description_)~e83ecb.md) — Creates an interface, consisting of a title generated from a localized string resource, an image and additional content, that you display when the content of your app is unavailable to users.
