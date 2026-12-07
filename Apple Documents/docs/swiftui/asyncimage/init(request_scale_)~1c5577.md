---
title: "init(request:scale:)"
path: /documentation/swiftui/asyncimage/init(request:scale:)
url: https://developer.apple.com/documentation/swiftui/asyncimage/init(request:scale:)
kind: init
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(request:scale:)

*Initializer*

Loads and displays an image from the specified URL load request.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
nonisolated init(request: URLRequest, scale: CGFloat = 1) where Content == Image
```

## Parameters

- `request`: The [`URLRequest`](../../foundation/urlrequest.md) of the image to display.
- `scale`: The scale to use for the image. The default is `1`. Set a different value when loading images designed for higher resolution displays. For example, set a value of `2` for an image that you would name with the `@2x` suffix if stored in a file on disk.

## Discussion

Until the image loads, SwiftUI displays a default placeholder. When the load operation completes successfully, SwiftUI updates the view to show the loaded image. If the operation fails, SwiftUI continues to display the placeholder. The following example loads and displays an icon from an example server:

```swift
AsyncImage(request: URLRequest(url: imageURL))
```

If you want to customize the placeholder or apply image-specific modifiers — like [`resizable(capInsets:resizingMode:)`](../image/resizable(capinsets_resizingmode_)~6b9b63.md) — to the loaded image, use the [`init(request:scale:content:placeholder:)`](init(request_scale_content_placeholder_)~495e47.md) initializer instead.

## See Also

### Loading an image with a URL request

- [`init(request:scale:content:placeholder:)`](init(request_scale_content_placeholder_)~495e47.md) — Loads and displays a modifiable image from the specified URL load request using a custom placeholder until the image loads.
- [`init(request:scale:transaction:content:)`](init(request_scale_transaction_content_)~d67125.md) — Loads and displays a modifiable image from the specified URL load request in phases.
