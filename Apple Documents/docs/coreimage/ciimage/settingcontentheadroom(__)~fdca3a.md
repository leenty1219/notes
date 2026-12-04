---
title: "settingContentHeadroom(_:)"
path: /documentation/coreimage/ciimage/settingcontentheadroom(_:)
url: https://developer.apple.com/documentation/coreimage/ciimage/settingcontentheadroom(_:)
kind: method
module: Core Image
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# settingContentHeadroom(_:)

*Instance Method*

Create an image by changing the receiver’s contentHeadroom property.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func settingContentHeadroom(_ headroom: Float) -> CIImage
```

## Return Value

 An autoreleased [`CIImage`](../ciimage.md).

## Discussion

Changing this value will alter the behavior of the `CIToneMapHeadroom` and `CISystemToneMap` filters.

- If the value is set to 0.0 then the returned image’s headroom is unknown.
- If the value is set to 1.0 then the returned image is SDR.
- If the value is set to greater 1.0 then the returned image is HDR.
- Otherwise the returned image’s headroom is unknown.
