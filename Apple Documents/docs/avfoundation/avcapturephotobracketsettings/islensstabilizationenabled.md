---
title: "isLensStabilizationEnabled"
path: /documentation/avfoundation/avcapturephotobracketsettings/islensstabilizationenabled
url: https://developer.apple.com/documentation/avfoundation/avcapturephotobracketsettings/islensstabilizationenabled
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isLensStabilizationEnabled

*Instance Property*

A Boolean value that specifies whether to stabilize the lens for the duration of the bracketed capture.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isLensStabilizationEnabled: Bool { get set }
```

## Mentioned in

- [Capturing a bracketed photo sequence](../capturing-a-bracketed-photo-sequence.md)

## Discussion

When this setting is [`true`](../../swift/true.md), the photo output uses optical image stabilization to hold the lens steady for the duration of the bracketed capture, helping to counter hand shake and produce a sharper bracket of images. The default setting is [`false`](../../swift/false.md).

You can enable this setting only if the photo output’s [`isLensStabilizationDuringBracketedCaptureSupported`](../avcapturephotooutput/islensstabilizationduringbracketedcapturesupported.md) property is [`true`](../../swift/true.md). The capture output validates this requirement when you call the [`capturePhoto(with:delegate:)`](../avcapturephotooutput/capturephoto(with_delegate_)~bcf59a.md) method. If your settings and delegate do not meet this requirement, that method raises an exception.

## See Also

### Working with bracketed settings

- [`bracketedSettings`](bracketedsettings.md) — An array describing the number of and settings for images to produce in a bracketed capture.
