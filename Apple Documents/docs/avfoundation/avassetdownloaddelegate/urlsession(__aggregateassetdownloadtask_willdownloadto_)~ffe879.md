---
title: "urlSession(_:aggregateAssetDownloadTask:willDownloadTo:)"
path: /documentation/avfoundation/avassetdownloaddelegate/urlsession(_:aggregateassetdownloadtask:willdownloadto:)
url: https://developer.apple.com/documentation/avfoundation/avassetdownloaddelegate/urlsession(_:aggregateassetdownloadtask:willdownloadto:)
kind: method
module: AVFoundation
platforms: "iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# urlSession(_:aggregateAssetDownloadTask:willDownloadTo:)

*Instance Method*

Tells the delegate the final location of the asset when the download completes.

**Availability:** iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
optional func urlSession(_ session: URLSession, aggregateAssetDownloadTask: AVAggregateAssetDownloadTask, willDownloadTo location: URL)
```

## Parameters

- `session`: The session the asset download task is on.
- `aggregateAssetDownloadTask`: The task that downloads the asset.
- `location`: The file URL to which the task downloads media.

## See Also

### Responding to aggregate download events

- [`urlSession(_:aggregateAssetDownloadTask:didLoad:totalTimeRangesLoaded:timeRangeExpectedToLoad:for:)`](urlsession(__aggregateassetdownloadtask_didload_totaltimerangesloaded_timerangeexpectedtoload_for_)~413f18.md) — Tells the delegate that the aggregate download task loaded a new time range. *(deprecated)*
- [`urlSession(_:aggregateAssetDownloadTask:didCompleteFor:)`](urlsession(__aggregateassetdownloadtask_didcompletefor_)~ccfd72.md) — Tells the delegate that a child task finished downloading a media selection. *(deprecated)*
