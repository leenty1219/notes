---
title: "urlSession(_:assetDownloadTask:didReceive:)"
path: /documentation/avfoundation/avassetdownloaddelegate/urlsession(_:assetdownloadtask:didreceive:)
url: https://developer.apple.com/documentation/avfoundation/avassetdownloaddelegate/urlsession(_:assetdownloadtask:didreceive:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# urlSession(_:assetDownloadTask:didReceive:)

*Instance Method*

Sent when a download task receives an AVMetricEvent.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
optional func urlSession(_ session: URLSession, assetDownloadTask: AVAssetDownloadTask, didReceive metricEvent: AVMetricEvent)
```

## Parameters

- `session`: The NSURLSession corresponding to this AVAssetDownloadTask.
- `assetDownloadTask`: The asset download task.
- `metricEvent`: The metric event received.

## See Also

### Responding to download events

- [`urlSession(_:assetDownloadTask:didResolve:)`](urlsession(__assetdownloadtask_didresolve_)~6ed135.md) — Tells the delegate that a download task resolved the media selection to download, including any automatic selections.
- [`urlSession(_:assetDownloadTask:didLoad:totalTimeRangesLoaded:timeRangeExpectedToLoad:)`](urlsession(__assetdownloadtask_didload_totaltimerangesloaded_timerangeexpectedtoload_)~9646b2.md) — Tells the delegate that a download task loaded a new time range. *(deprecated)*
- [`urlSession(_:assetDownloadTask:didFinishDownloadingTo:)`](urlsession(__assetdownloadtask_didfinishdownloadingto_)~756f10.md) — Tells the delegate that a download task finished downloading the requested asset. *(deprecated)*
- [`urlSession(_:assetDownloadTask:willDownloadVariants:)`](urlsession(__assetdownloadtask_willdownloadvariants_)~4158f2.md) — Tells the delegate that a download task completed variant selection.
- [`urlSession(_:assetDownloadTask:willDownloadTo:)`](urlsession(__assetdownloadtask_willdownloadto_)~4e6829.md) — Tells the delegate when a download task determines its download location.
