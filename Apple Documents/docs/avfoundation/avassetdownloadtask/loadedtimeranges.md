---
title: "loadedTimeRanges"
path: /documentation/avfoundation/avassetdownloadtask/loadedtimeranges
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadtask/loadedtimeranges
kind: property
module: AVFoundation
platforms: "iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# loadedTimeRanges

*Instance Property*

The time ranges of the downloaded media that are ready for playback.

**Availability:** iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
var loadedTimeRanges: [NSValue] { get }
```

## Discussion

The time ranges that this property provides may be discontinuous.

## See Also

### Accessing task information

- [`urlAsset`](urlasset.md) — The asset that this task downloads.
- [`options`](options.md) — The configuration options for the task. *(deprecated)*
- [`destinationURL`](destinationurl.md) — The local file URL to where the task downloads the asset. *(deprecated)*
