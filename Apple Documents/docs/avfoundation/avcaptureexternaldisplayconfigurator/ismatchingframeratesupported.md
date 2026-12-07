---
title: "isMatchingFrameRateSupported"
path: /documentation/avfoundation/avcaptureexternaldisplayconfigurator/ismatchingframeratesupported
url: https://developer.apple.com/documentation/avfoundation/avcaptureexternaldisplayconfigurator/ismatchingframeratesupported
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# isMatchingFrameRateSupported

*Type Property*

Whether the external display supports matching frame rate to a capture device.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
class var isMatchingFrameRateSupported: Bool { get }
```

## Discussion

If `true`, you may instantiate a configurator with a configuration specifying [`shouldMatchFrameRate`](../avcaptureexternaldisplayconfiguration/shouldmatchframerate.md) set to `true`.

## See Also

### Determining configuration support

- [`isPreferredResolutionSupported`](ispreferredresolutionsupported.md) — Whether the external display supports configuration to your preferred resolution.
- [`isBypassingColorSpaceConversionSupported`](isbypassingcolorspaceconversionsupported.md) — Whether the external display supports bypassing color space conversion.
