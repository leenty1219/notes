---
title: "init(imageData:identifierHint:)"
path: /documentation/coreimage/cirawfilter/init(imagedata:identifierhint:)
url: https://developer.apple.com/documentation/coreimage/cirawfilter/init(imagedata:identifierhint:)
kind: init
module: Core Image
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# init(imageData:identifierHint:)

*Initializer*

Creates a RAW filter from the image data and type hint that you specify.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
convenience init?(imageData data: Data, identifierHint: String?)
```

## Parameters

- `data`: The image data.
- `identifierHint`: A string that identifies the image type.

## See Also

### Creating a filter

- [`init(cvPixelBuffer:properties:)`](init(cvpixelbuffer_properties_)-6209q~ebd109.md) — Creates a RAW filter from the pixel buffer and its properties that you specify.
- [`init(imageURL:)`](init(imageurl_)~8ee270.md) — Creates a RAW filter from the image at the URL location that you specify.
