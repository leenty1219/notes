---
title: "AVAssetDownloadTaskMinimumRequiredMediaBitrateKey"
path: /documentation/avfoundation/avassetdownloadtaskminimumrequiredmediabitratekey
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadtaskminimumrequiredmediabitratekey
kind: var
module: AVFoundation
platforms: "iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# AVAssetDownloadTaskMinimumRequiredMediaBitrateKey

*Global Variable*

A key that indicates the minimum bit rate of the variant to download.

**Availability:** iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
let AVAssetDownloadTaskMinimumRequiredMediaBitrateKey: String
```

## Discussion

By default, a download task selects the highest bit rate variant available. To download a variant of a particular size, provide an [`NSNumber`](../foundation/nsnumber.md) value that indicates the preferred bit rate.

## See Also

### Download option keys

- [`AVAssetDownloadTaskMinimumRequiredPresentationSizeKey`](avassetdownloadtaskminimumrequiredpresentationsizekey.md) — A key that indicates the minimum presentation size of the variant to download. *(deprecated)*
- [`AVAssetDownloadTaskMediaSelectionKey`](avassetdownloadtaskmediaselectionkey.md) — A key that indicates which media selection to download. *(deprecated)*
- [`AVAssetDownloadTaskMediaSelectionPrefersMultichannelKey`](avassetdownloadtaskmediaselectionprefersmultichannelkey.md) — A key that indicates whether the task downloads media selections with support for multichannel playback, when available. *(deprecated)*
- [`AVAssetDownloadTaskPrefersHDRKey`](avassetdownloadtaskprefershdrkey.md) — A key that indicates whether the task downloads HDR instead of SDR video, when available. *(deprecated)*
- [`AVAssetDownloadTaskPrefersLosslessAudioKey`](avassetdownloadtaskpreferslosslessaudiokey.md) — A key that indicates whether the task downloads media selections in lossless audio format, when available. *(deprecated)*
