---
title: "AVAssetDownloadTaskMediaSelectionPrefersMultichannelKey"
path: /documentation/avfoundation/avassetdownloadtaskmediaselectionprefersmultichannelkey
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadtaskmediaselectionprefersmultichannelkey
kind: var
module: AVFoundation
platforms: "iOS 13.0+ (deprecated 27.0), iPadOS 13.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# AVAssetDownloadTaskMediaSelectionPrefersMultichannelKey

*Global Variable*

A key that indicates whether the task downloads media selections with support for multichannel playback, when available.

**Availability:** iOS 13.0+ (deprecated 27.0), iPadOS 13.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
let AVAssetDownloadTaskMediaSelectionPrefersMultichannelKey: String
```

## Discussion

By default, download tasks retrieve the variant’s stereo audio and the most capable multichannel rendition available. Provide a Boolean value of [`false`](../swift/false.md) to disable this behavior.

## See Also

### Download option keys

- [`AVAssetDownloadTaskMinimumRequiredMediaBitrateKey`](avassetdownloadtaskminimumrequiredmediabitratekey.md) — A key that indicates the minimum bit rate of the variant to download. *(deprecated)*
- [`AVAssetDownloadTaskMinimumRequiredPresentationSizeKey`](avassetdownloadtaskminimumrequiredpresentationsizekey.md) — A key that indicates the minimum presentation size of the variant to download. *(deprecated)*
- [`AVAssetDownloadTaskMediaSelectionKey`](avassetdownloadtaskmediaselectionkey.md) — A key that indicates which media selection to download. *(deprecated)*
- [`AVAssetDownloadTaskPrefersHDRKey`](avassetdownloadtaskprefershdrkey.md) — A key that indicates whether the task downloads HDR instead of SDR video, when available. *(deprecated)*
- [`AVAssetDownloadTaskPrefersLosslessAudioKey`](avassetdownloadtaskpreferslosslessaudiokey.md) — A key that indicates whether the task downloads media selections in lossless audio format, when available. *(deprecated)*
