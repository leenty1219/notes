---
title: "init(imageURL:)"
path: /documentation/coreimage/cirawfilter/init(imageurl:)
url: https://developer.apple.com/documentation/coreimage/cirawfilter/init(imageurl:)
kind: init
module: Core Image
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# init(imageURL:)

*Initializer*

Creates a RAW filter from the image at the URL location that you specify.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
convenience init?(imageURL url: URL)
```

## Parameters

- `url`: The URL location of the image.

## See Also

### Creating a filter

- [`init(cvPixelBuffer:properties:)`](init(cvpixelbuffer_properties_)-6209q~ebd109.md) — Creates a RAW filter from the pixel buffer and its properties that you specify.
- [`init(imageData:identifierHint:)`](init(imagedata_identifierhint_)~456f1f.md) — Creates a RAW filter from the image data and type hint that you specify.
