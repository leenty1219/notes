---
title: "embedsPortraitEffectsMatteInPhoto"
path: /documentation/avfoundation/avcapturephotosettings/embedsportraiteffectsmatteinphoto
url: https://developer.apple.com/documentation/avfoundation/avcapturephotosettings/embedsportraiteffectsmatteinphoto
kind: property
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# embedsPortraitEffectsMatteInPhoto

*Instance Property*

Specifies whether the portrait effects matte captured with ths photo should be written to the photo’s file structure.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var embedsPortraitEffectsMatteInPhoto: Bool { get set }
```

## Discussion

The default is [`true`](../../swift/true.md), which tells AV Foundation to embed the portrait effects matte images as HEIF and JPEG in the photo.

This property is ignored if [`isPortraitEffectsMatteDeliveryEnabled`](isportraiteffectsmattedeliveryenabled.md) is set to [`false`](../../swift/false.md). AV Foundation includes the portrait effects matte only if both this property and [`isPortraitEffectsMatteDeliveryEnabled`](isportraiteffectsmattedeliveryenabled.md) are set to [`true`](../../swift/true.md).

## See Also

### Capturing Portrait Effects matte

- [`isPortraitEffectsMatteDeliveryEnabled`](isportraiteffectsmattedeliveryenabled.md) — Specifies whether a portrait effects matte should be captured along with the photo.
