---
title: "init(_:image:content:)"
path: /documentation/swiftui/controlgroup/init(_:image:content:)
url: https://developer.apple.com/documentation/swiftui/controlgroup/init(_:image:content:)
kind: init
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# init(_:image:content:)

*Initializer*

Creates a new control group with the specified content that generates its label from a localized string resource and image resource.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
@export(implementation) nonisolated init<C>(_ titleResource: LocalizedStringResource, image: ImageResource, @ContentBuilder content: () -> C) where Content == LabeledControlGroupContent<C, Label<Text, Image>>, C : View
```

## Parameters

- `titleResource`: Text resource for the group’s localized title, that describes the contents of the group.
- `image`: The name of the image resource to look up.
- `content`: The content to display.

## See Also

### Creating a control group with an image

- [`init(_:systemImage:content:)`](init(__systemimage_content_)~e6c85a.md) — Creates a new control group with the specified content that generates its label from a string and image name.
