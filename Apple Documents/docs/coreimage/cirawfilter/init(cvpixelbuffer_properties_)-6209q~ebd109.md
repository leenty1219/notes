---
title: "init(cvPixelBuffer:properties:)"
path: /documentation/coreimage/cirawfilter/init(cvpixelbuffer:properties:)-6209q
url: https://developer.apple.com/documentation/coreimage/cirawfilter/init(cvpixelbuffer:properties:)-6209q
kind: init
module: Core Image
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# init(cvPixelBuffer:properties:)

*Initializer*

Creates a RAW filter from the pixel buffer and its properties that you specify.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
convenience init?(cvPixelBuffer buffer: CVPixelBuffer, properties: [AnyHashable : Any])
```

## Parameters

- `buffer`: A Core Video pixel buffer.
- `properties`: A dictionary that defines the properties of the pixel buffer.

## See Also

### Creating a filter

- [`init(imageData:identifierHint:)`](init(imagedata_identifierhint_)~456f1f.md) — Creates a RAW filter from the image data and type hint that you specify.
- [`init(imageURL:)`](init(imageurl_)~8ee270.md) — Creates a RAW filter from the image at the URL location that you specify.
