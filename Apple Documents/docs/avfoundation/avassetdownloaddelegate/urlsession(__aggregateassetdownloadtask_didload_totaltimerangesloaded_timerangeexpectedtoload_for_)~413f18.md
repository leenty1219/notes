---
title: "urlSession(_:aggregateAssetDownloadTask:didLoad:totalTimeRangesLoaded:timeRangeExpectedToLoad:for:)"
path: /documentation/avfoundation/avassetdownloaddelegate/urlsession(_:aggregateassetdownloadtask:didload:totaltimerangesloaded:timerangeexpectedtoload:for:)
url: https://developer.apple.com/documentation/avfoundation/avassetdownloaddelegate/urlsession(_:aggregateassetdownloadtask:didload:totaltimerangesloaded:timerangeexpectedtoload:for:)
kind: method
module: AVFoundation
platforms: "iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# urlSession(_:aggregateAssetDownloadTask:didLoad:totalTimeRangesLoaded:timeRangeExpectedToLoad:for:)

*Instance Method*

Tells the delegate that the aggregate download task loaded a new time range.

**Availability:** iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
optional func urlSession(_ session: URLSession, aggregateAssetDownloadTask: AVAggregateAssetDownloadTask, didLoad timeRange: CMTimeRange, totalTimeRangesLoaded loadedTimeRanges: [NSValue], timeRangeExpectedToLoad: CMTimeRange, for mediaSelection: AVMediaSelection)
```

## Parameters

- `session`: The session the asset download task is on.
- `aggregateAssetDownloadTask`: The download task that loaded a new time range.
- `timeRange`: A [`CMTimeRange`](../../coremedia/cmtimerange.md) value that indicates the time range the task loaded since the last call to this method.
- `loadedTimeRanges`: An array of CMTimeRange values that indicate the time ranges the task has downloaded so far.
- `timeRangeExpectedToLoad`: A CMTimeRange value that indicates the expected duration of the downloaded asset.
- `mediaSelection`: The media selection the task is downloading.

## See Also

### Responding to aggregate download events

- [`urlSession(_:aggregateAssetDownloadTask:willDownloadTo:)`](urlsession(__aggregateassetdownloadtask_willdownloadto_)~ffe879.md) — Tells the delegate the final location of the asset when the download completes. *(deprecated)*
- [`urlSession(_:aggregateAssetDownloadTask:didCompleteFor:)`](urlsession(__aggregateassetdownloadtask_didcompletefor_)~ccfd72.md) — Tells the delegate that a child task finished downloading a media selection. *(deprecated)*
