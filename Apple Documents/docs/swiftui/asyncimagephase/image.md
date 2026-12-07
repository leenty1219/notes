---
title: "image"
path: /documentation/swiftui/asyncimagephase/image
url: https://developer.apple.com/documentation/swiftui/asyncimagephase/image
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# image

*Instance Property*

The loaded image, if any.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var image: Image? { get }
```

## Discussion

If this value isn’t `nil`, the image load operation has finished, and you can use the image to update the view. You can use the image directly, or you can modify it in some way. For example, you can add a [`resizable(capInsets:resizingMode:)`](../image/resizable(capinsets_resizingmode_)~6b9b63.md) modifier to make the image resizable.
