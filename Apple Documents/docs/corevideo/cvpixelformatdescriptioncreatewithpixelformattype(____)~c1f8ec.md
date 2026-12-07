---
title: "CVPixelFormatDescriptionCreateWithPixelFormatType(_:_:)"
path: /documentation/corevideo/cvpixelformatdescriptioncreatewithpixelformattype(_:_:)
url: https://developer.apple.com/documentation/corevideo/cvpixelformatdescriptioncreatewithpixelformattype(_:_:)
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVPixelFormatDescriptionCreateWithPixelFormatType(_:_:)

*Function*

Creates a pixel format description from a given `OSType` identifier.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CVPixelFormatDescriptionCreateWithPixelFormatType(_ allocator: CFAllocator?, _ pixelFormat: OSType) -> CFDictionary?
```

## Parameters

- `allocator`: The allocator to use when creating the description. Pass `NULL` to specify the default allocator.
- `pixelFormat`: A four-character code that identifies the pixel format you want to obtain.

## Return Value

A Core Foundation dictionary containing the pixel format description. See [Pixel Format Description Keys](pixel-format-description-keys.md) for a list of keys relevant to the format description.

## See Also

### Creating Format Descriptions

- [`CVPixelFormatDescriptionRegisterDescriptionWithPixelFormatType(_:_:)`](cvpixelformatdescriptionregisterdescriptionwithpixelformattype(____)~19ed4b.md) — Registers a pixel format description with Core Video.
