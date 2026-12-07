---
title: "urlSession(_:assetDownloadTask:willDownloadTo:)"
path: /documentation/avfoundation/avassetdownloaddelegate/urlsession(_:assetdownloadtask:willdownloadto:)
url: https://developer.apple.com/documentation/avfoundation/avassetdownloaddelegate/urlsession(_:assetdownloadtask:willdownloadto:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 14.0+, visionOS 1.0+, watchOS 10.0+"
---

# urlSession(_:assetDownloadTask:willDownloadTo:)

*Instance Method*

Tells the delegate when a download task determines its download location.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 14.0+, visionOS 1.0+, watchOS 10.0+

```swift
optional func urlSession(_ session: URLSession, assetDownloadTask: AVAssetDownloadTask, willDownloadTo location: URL)
```

## Parameters

- `session`: The session the asset download task is on.
- `assetDownloadTask`: The download task.
- `location`: The URL the task downloads the asset to.

## Discussion

Save the returned URL to instantiate the asset in the future.

## See Also

### Responding to download events

- [`urlSession(_:assetDownloadTask:didResolve:)`](urlsession(__assetdownloadtask_didresolve_)~6ed135.md) — Tells the delegate that a download task resolved the media selection to download, including any automatic selections.
- [`urlSession(_:assetDownloadTask:didLoad:totalTimeRangesLoaded:timeRangeExpectedToLoad:)`](urlsession(__assetdownloadtask_didload_totaltimerangesloaded_timerangeexpectedtoload_)~9646b2.md) — Tells the delegate that a download task loaded a new time range. *(deprecated)*
- [`urlSession(_:assetDownloadTask:didFinishDownloadingTo:)`](urlsession(__assetdownloadtask_didfinishdownloadingto_)~756f10.md) — Tells the delegate that a download task finished downloading the requested asset. *(deprecated)*
- [`urlSession(_:assetDownloadTask:willDownloadVariants:)`](urlsession(__assetdownloadtask_willdownloadvariants_)~4158f2.md) — Tells the delegate that a download task completed variant selection.
- [`urlSession(_:assetDownloadTask:didReceive:)`](urlsession(__assetdownloadtask_didreceive_)~6955c1.md) — Sent when a download task receives an AVMetricEvent.
