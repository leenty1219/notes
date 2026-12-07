---
title: "isDepthDataFiltered"
path: /documentation/avfoundation/avcapturephotosettings/isdepthdatafiltered
url: https://developer.apple.com/documentation/avfoundation/avcapturephotosettings/isdepthdatafiltered
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isDepthDataFiltered

*Instance Property*

A Boolean value that determines whether to smooth noise and fill in missing values in depth data output.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isDepthDataFiltered: Bool { get set }
```

## Discussion

When this property is [`true`](../../swift/true.md) (the default), and depth data capture is enabled with the [`isDepthDataDeliveryEnabled`](isdepthdatadeliveryenabled.md) property, the capture system smooths noise and fills in missing values (caused by low light or lens occlusion) in depth data maps by temporally interpolating between previous and subsequent frames of captured depth data.

Filtering depth data makes it more useful for applying visual effects to a companion image, but alters the data such that it may no longer be suitable for computer vision tasks. (In an unfiltered depth map, missing values are represented as `NaN`.) Set this property to [`false`](../../swift/false.md) to disable filtering and receive unfiltered depth data.

## See Also

### Capturing depth data

- [`isDepthDataDeliveryEnabled`](isdepthdatadeliveryenabled.md) — A Boolean value that determines whether the photo output captures depth data along with the photo.
- [`embedsDepthDataInPhoto`](embedsdepthdatainphoto.md) — A Boolean value that determines whether any depth data captured with the photo is included when generating output file data.
