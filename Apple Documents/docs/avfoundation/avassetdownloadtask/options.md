---
title: "options"
path: /documentation/avfoundation/avassetdownloadtask/options
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadtask/options
kind: property
module: AVFoundation
platforms: "iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# options

*Instance Property*

The configuration options for the task.

**Availability:** iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
var options: [String : Any]? { get }
```

## See Also

### Accessing task information

- [`urlAsset`](urlasset.md) — The asset that this task downloads.
- [`loadedTimeRanges`](loadedtimeranges.md) — The time ranges of the downloaded media that are ready for playback. *(deprecated)*
- [`destinationURL`](destinationurl.md) — The local file URL to where the task downloads the asset. *(deprecated)*
