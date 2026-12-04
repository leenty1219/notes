---
title: "CVPixelFormatTypeCopyFourCharCodeString(_:)"
path: /documentation/corevideo/cvpixelformattypecopyfourcharcodestring(_:)
url: https://developer.apple.com/documentation/corevideo/cvpixelformattypecopyfourcharcodestring(_:)
kind: func
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVPixelFormatTypeCopyFourCharCodeString(_:)

*Function*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func CVPixelFormatTypeCopyFourCharCodeString(_ pixelFormat: OSType) -> CFString
```

## Parameters

- `pixelFormat`: The pixel format to convert

## Return Value

A string with a user displayable conversion of a pixel format.

## Discussion

Creates a string with a formatted representation of a pixel format
