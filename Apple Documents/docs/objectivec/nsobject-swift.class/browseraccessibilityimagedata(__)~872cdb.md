---
title: "browserAccessibilityImageData(_:)"
path: /documentation/objectivec/nsobject-swift.class/browseraccessibilityimagedata(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/browseraccessibilityimagedata(_:)
kind: method
module: Objective-C Runtime
platforms: "iOS 27.0+, iPadOS 27.0+, macOS, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# browserAccessibilityImageData(_:)

*Instance Method*

**Availability:** iOS 27.0+, iPadOS 27.0+, macOS, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func browserAccessibilityImageData(_ attributes: [AnyHashable : Any]) -> CVPixelBuffer?
```

## Parameters

- `attributes`: A dictionary of CVPixelBuffer attributes specifying the desired format and size.

## Return Value

A CVPixelBuffer containing the image pixel data, or NULL if this element does not represent an image or the requested pixel format is unsupported. The caller is responsible for releasing the returned pixel buffer.

## Discussion

Returns image pixel data for this element as a CVPixelBuffer.

Supported keys: kCVPixelBufferPixelFormatTypeKey (NSNumber / OSType) — The desired pixel format, e.g. kCVPixelFormatType_32RGBA. Required. kCVPixelBufferWidthKey  (NSNumber) — Target image width in pixels. Absent means native width. kCVPixelBufferHeightKey (NSNumber) — Target image height in pixels. Absent means native height.
