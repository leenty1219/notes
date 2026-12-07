---
title: "urlSession(_:aggregateAssetDownloadTask:didCompleteFor:)"
path: /documentation/avfoundation/avassetdownloaddelegate/urlsession(_:aggregateassetdownloadtask:didcompletefor:)
url: https://developer.apple.com/documentation/avfoundation/avassetdownloaddelegate/urlsession(_:aggregateassetdownloadtask:didcompletefor:)
kind: method
module: AVFoundation
platforms: "iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# urlSession(_:aggregateAssetDownloadTask:didCompleteFor:)

*Instance Method*

Tells the delegate that a child task finished downloading a media selection.

**Availability:** iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
optional func urlSession(_ session: URLSession, aggregateAssetDownloadTask: AVAggregateAssetDownloadTask, didCompleteFor mediaSelection: AVMediaSelection)
```

## Parameters

- `session`: The session the asset download task is on.
- `aggregateAssetDownloadTask`: The download task that finished downloading the media selection.
- `mediaSelection`: The downloaded media selection.

## See Also

### Responding to aggregate download events

- [`urlSession(_:aggregateAssetDownloadTask:willDownloadTo:)`](urlsession(__aggregateassetdownloadtask_willdownloadto_)~ffe879.md) — Tells the delegate the final location of the asset when the download completes. *(deprecated)*
- [`urlSession(_:aggregateAssetDownloadTask:didLoad:totalTimeRangesLoaded:timeRangeExpectedToLoad:for:)`](urlsession(__aggregateassetdownloadtask_didload_totaltimerangesloaded_timerangeexpectedtoload_for_)~413f18.md) — Tells the delegate that the aggregate download task loaded a new time range. *(deprecated)*
