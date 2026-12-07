---
title: "isPreferredResolutionSupported"
path: /documentation/avfoundation/avcaptureexternaldisplayconfigurator/ispreferredresolutionsupported
url: https://developer.apple.com/documentation/avfoundation/avcaptureexternaldisplayconfigurator/ispreferredresolutionsupported
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# isPreferredResolutionSupported

*Type Property*

Whether the external display supports configuration to your preferred resolution.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
class var isPreferredResolutionSupported: Bool { get }
```

## Discussion

If `true`, you may instantiate a configurator with a configuration specifying [`preferredResolution`](../avcaptureexternaldisplayconfiguration/preferredresolution.md) set to `true`.

## See Also

### Determining configuration support

- [`isMatchingFrameRateSupported`](ismatchingframeratesupported.md) — Whether the external display supports matching frame rate to a capture device.
- [`isBypassingColorSpaceConversionSupported`](isbypassingcolorspaceconversionsupported.md) — Whether the external display supports bypassing color space conversion.
