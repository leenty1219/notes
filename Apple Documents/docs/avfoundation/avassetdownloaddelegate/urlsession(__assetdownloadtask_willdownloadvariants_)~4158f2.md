---
title: "urlSession(_:assetDownloadTask:willDownloadVariants:)"
path: /documentation/avfoundation/avassetdownloaddelegate/urlsession(_:assetdownloadtask:willdownloadvariants:)
url: https://developer.apple.com/documentation/avfoundation/avassetdownloaddelegate/urlsession(_:assetdownloadtask:willdownloadvariants:)
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+, watchOS 10.0+"
---

# urlSession(_:assetDownloadTask:willDownloadVariants:)

*Instance Method*

Tells the delegate that a download task completed variant selection.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+, watchOS 10.0+

```swift
optional func urlSession(_ session: URLSession, assetDownloadTask: AVAssetDownloadTask, willDownloadVariants variants: [AVAssetVariant])
```

## Parameters

- `session`: The session the asset download task is on.
- `assetDownloadTask`: The task that finished selecting variant selection.
- `variants`: The asset variants to download.

## See Also

### Responding to download events

- [`urlSession(_:assetDownloadTask:didResolve:)`](urlsession(__assetdownloadtask_didresolve_)~6ed135.md) — Tells the delegate that a download task resolved the media selection to download, including any automatic selections.
- [`urlSession(_:assetDownloadTask:didLoad:totalTimeRangesLoaded:timeRangeExpectedToLoad:)`](urlsession(__assetdownloadtask_didload_totaltimerangesloaded_timerangeexpectedtoload_)~9646b2.md) — Tells the delegate that a download task loaded a new time range. *(deprecated)*
- [`urlSession(_:assetDownloadTask:didFinishDownloadingTo:)`](urlsession(__assetdownloadtask_didfinishdownloadingto_)~756f10.md) — Tells the delegate that a download task finished downloading the requested asset. *(deprecated)*
- [`urlSession(_:assetDownloadTask:willDownloadTo:)`](urlsession(__assetdownloadtask_willdownloadto_)~4e6829.md) — Tells the delegate when a download task determines its download location.
- [`urlSession(_:assetDownloadTask:didReceive:)`](urlsession(__assetdownloadtask_didreceive_)~6955c1.md) — Sent when a download task receives an AVMetricEvent.
