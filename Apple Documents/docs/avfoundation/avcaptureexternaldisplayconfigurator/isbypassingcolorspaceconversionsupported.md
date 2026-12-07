---
title: "isBypassingColorSpaceConversionSupported"
path: /documentation/avfoundation/avcaptureexternaldisplayconfigurator/isbypassingcolorspaceconversionsupported
url: https://developer.apple.com/documentation/avfoundation/avcaptureexternaldisplayconfigurator/isbypassingcolorspaceconversionsupported
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# isBypassingColorSpaceConversionSupported

*Type Property*

Whether the external display supports bypassing color space conversion.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
class var isBypassingColorSpaceConversionSupported: Bool { get }
```

## Discussion

If `true`, you may instantiate a configurator with a configuration specifying [`bypassColorSpaceConversion`](../avcaptureexternaldisplayconfiguration/bypasscolorspaceconversion.md) set to `true`.

## See Also

### Determining configuration support

- [`isMatchingFrameRateSupported`](ismatchingframeratesupported.md) — Whether the external display supports matching frame rate to a capture device.
- [`isPreferredResolutionSupported`](ispreferredresolutionsupported.md) — Whether the external display supports configuration to your preferred resolution.
