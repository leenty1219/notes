---
title: "isAppleProRAWEnabled"
path: /documentation/avfoundation/avcapturephotooutput/isappleprorawenabled
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/isappleprorawenabled
kind: property
module: AVFoundation
platforms: "iOS 14.3+, iPadOS 14.3+, Mac Catalyst 14.3+, tvOS 17.0+"
---

# isAppleProRAWEnabled

*Instance Property*

A Boolean value that indicates whether you’ve configured the photo output to deliver Apple ProRAW formats.

**Availability:** iOS 14.3+, iPadOS 14.3+, Mac Catalyst 14.3+, tvOS 17.0+

```swift
var isAppleProRAWEnabled: Bool { get set }
```

## Mentioned in

- [Capturing photos in RAW and Apple ProRAW formats](../capturing-photos-in-raw-and-apple-proraw-formats.md)

## Discussion

If [`isAppleProRAWSupported`](isappleprorawsupported.md) returns [`true`](../../swift/true.md), you can enable Apple ProRAW capture by setting this property to [`true`](../../swift/true.md). Compared to photos taken in Bayer RAW format, the system demosaics and partially processes Apple ProRAW photos. They’re still scene-referred, however, and allow capturing RAW photos in modes that don’t have a traditional Bayer RAW format available, such as modes that rely on fusing multiple captures.

Apple ProRAW formats aren’t supported on all platforms and devices. You can determine the pixel formats the system supports by querying the [`availableRawPhotoPixelFormatTypes`](availablerawphotopixelformattypes-9t9k5.md) property. Use the [`isBayerRAWPixelFormat(_:)`](isbayerrawpixelformat(__)~7d1d3d.md) or [`isAppleProRAWPixelFormat(_:)`](isappleprorawpixelformat(__)~0b022f.md) method to determine whether the pixel format is Bayer RAW or Apple ProRAW, respectively.

This property is key-value observable.

> **Tip**
>
>  Set this property to [`true`](../../swift/true.md) before calling [`startRunning()`](../avcapturesession/startrunning().md) on the capture session. Enabling this property later requires a lengthy reconfiguration of the capture pipeline.

## See Also

### Configuring ProRAW support

- [`isAppleProRAWSupported`](isappleprorawsupported.md) — A Boolean value that indicates whether the current device and configuration supports Apple ProRAW pixel formats.
