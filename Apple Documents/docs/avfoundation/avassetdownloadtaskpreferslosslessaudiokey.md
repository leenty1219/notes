---
title: "AVAssetDownloadTaskPrefersLosslessAudioKey"
path: /documentation/avfoundation/avassetdownloadtaskpreferslosslessaudiokey
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadtaskpreferslosslessaudiokey
kind: var
module: AVFoundation
platforms: "iOS 14.5+ (deprecated 27.0), iPadOS 14.5+ (deprecated 27.0), Mac Catalyst 14.5+ (deprecated 27.0), macOS 11.3+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# AVAssetDownloadTaskPrefersLosslessAudioKey

*Global Variable*

A key that indicates whether the task downloads media selections in lossless audio format, when available.

**Availability:** iOS 14.5+ (deprecated 27.0), iPadOS 14.5+ (deprecated 27.0), Mac Catalyst 14.5+ (deprecated 27.0), macOS 11.3+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
let AVAssetDownloadTaskPrefersLosslessAudioKey: String
```

## Discussion

By default, a download task prefers downloading lossy audio formats. Provide a Boolean value of [`true`](../swift/true.md) to change this behavior.

## See Also

### Download option keys

- [`AVAssetDownloadTaskMinimumRequiredMediaBitrateKey`](avassetdownloadtaskminimumrequiredmediabitratekey.md) — A key that indicates the minimum bit rate of the variant to download. *(deprecated)*
- [`AVAssetDownloadTaskMinimumRequiredPresentationSizeKey`](avassetdownloadtaskminimumrequiredpresentationsizekey.md) — A key that indicates the minimum presentation size of the variant to download. *(deprecated)*
- [`AVAssetDownloadTaskMediaSelectionKey`](avassetdownloadtaskmediaselectionkey.md) — A key that indicates which media selection to download. *(deprecated)*
- [`AVAssetDownloadTaskMediaSelectionPrefersMultichannelKey`](avassetdownloadtaskmediaselectionprefersmultichannelkey.md) — A key that indicates whether the task downloads media selections with support for multichannel playback, when available. *(deprecated)*
- [`AVAssetDownloadTaskPrefersHDRKey`](avassetdownloadtaskprefershdrkey.md) — A key that indicates whether the task downloads HDR instead of SDR video, when available. *(deprecated)*
