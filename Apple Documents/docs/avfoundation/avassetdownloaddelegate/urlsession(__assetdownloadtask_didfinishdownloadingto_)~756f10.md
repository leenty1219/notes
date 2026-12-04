---
title: "urlSession(_:assetDownloadTask:didFinishDownloadingTo:)"
path: /documentation/avfoundation/avassetdownloaddelegate/urlsession(_:assetdownloadtask:didfinishdownloadingto:)
url: https://developer.apple.com/documentation/avfoundation/avassetdownloaddelegate/urlsession(_:assetdownloadtask:didfinishdownloadingto:)
kind: method
module: AVFoundation
platforms: "iOS 10.0+ (deprecated 27.0), iPadOS 10.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 10.0+ (deprecated 27.0)"
---

# urlSession(_:assetDownloadTask:didFinishDownloadingTo:)

*Instance Method*

Tells the delegate that a download task finished downloading the requested asset.

**Availability:** iOS 10.0+ (deprecated 27.0), iPadOS 10.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 10.0+ (deprecated 27.0)

```swift
optional func urlSession(_ session: URLSession, assetDownloadTask: AVAssetDownloadTask, didFinishDownloadingTo location: URL)
```

## Parameters

- `session`: The session the asset download task is on.
- `assetDownloadTask`: The download task whose downloaded completed.
- `location`: The download location of the asset.

## Discussion

Don’t move the downloaded asset from this location. Downloaded assets must remain at the system-provided URL. Instead, save a persistent reference to this URL for future use.

## See Also

### Responding to download events

- [`urlSession(_:assetDownloadTask:didResolve:)`](urlsession(__assetdownloadtask_didresolve_)~6ed135.md) — Tells the delegate that a download task resolved the media selection to download, including any automatic selections.
- [`urlSession(_:assetDownloadTask:didLoad:totalTimeRangesLoaded:timeRangeExpectedToLoad:)`](urlsession(__assetdownloadtask_didload_totaltimerangesloaded_timerangeexpectedtoload_)~9646b2.md) — Tells the delegate that a download task loaded a new time range. *(deprecated)*
- [`urlSession(_:assetDownloadTask:willDownloadVariants:)`](urlsession(__assetdownloadtask_willdownloadvariants_)~4158f2.md) — Tells the delegate that a download task completed variant selection.
- [`urlSession(_:assetDownloadTask:willDownloadTo:)`](urlsession(__assetdownloadtask_willdownloadto_)~4e6829.md) — Tells the delegate when a download task determines its download location.
- [`urlSession(_:assetDownloadTask:didReceive:)`](urlsession(__assetdownloadtask_didreceive_)~6955c1.md) — Sent when a download task receives an AVMetricEvent.
