---
title: "AVAssetDownloadDelegate"
path: /documentation/avfoundation/avassetdownloaddelegate
url: https://developer.apple.com/documentation/avfoundation/avassetdownloaddelegate
kind: protocol
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 10.0+"
---

# AVAssetDownloadDelegate

*Protocol*

A protocol that defines the methods to implement to respond to asset-download events.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 10.0+

```swift
protocol AVAssetDownloadDelegate : URLSessionTaskDelegate
```

## Topics

### Responding to download events

- [`urlSession(_:assetDownloadTask:didResolve:)`](avassetdownloaddelegate/urlsession(__assetdownloadtask_didresolve_)~6ed135.md) — Tells the delegate that a download task resolved the media selection to download, including any automatic selections.
- [`urlSession(_:assetDownloadTask:didLoad:totalTimeRangesLoaded:timeRangeExpectedToLoad:)`](avassetdownloaddelegate/urlsession(__assetdownloadtask_didload_totaltimerangesloaded_timerangeexpectedtoload_)~9646b2.md) — Tells the delegate that a download task loaded a new time range. *(deprecated)*
- [`urlSession(_:assetDownloadTask:didFinishDownloadingTo:)`](avassetdownloaddelegate/urlsession(__assetdownloadtask_didfinishdownloadingto_)~756f10.md) — Tells the delegate that a download task finished downloading the requested asset. *(deprecated)*
- [`urlSession(_:assetDownloadTask:willDownloadVariants:)`](avassetdownloaddelegate/urlsession(__assetdownloadtask_willdownloadvariants_)~4158f2.md) — Tells the delegate that a download task completed variant selection.
- [`urlSession(_:assetDownloadTask:willDownloadTo:)`](avassetdownloaddelegate/urlsession(__assetdownloadtask_willdownloadto_)~4e6829.md) — Tells the delegate when a download task determines its download location.
- [`urlSession(_:assetDownloadTask:didReceive:)`](avassetdownloaddelegate/urlsession(__assetdownloadtask_didreceive_)~6955c1.md) — Sent when a download task receives an AVMetricEvent.

### Responding to aggregate download events

- [`urlSession(_:aggregateAssetDownloadTask:willDownloadTo:)`](avassetdownloaddelegate/urlsession(__aggregateassetdownloadtask_willdownloadto_)~ffe879.md) — Tells the delegate the final location of the asset when the download completes. *(deprecated)*
- [`urlSession(_:aggregateAssetDownloadTask:didLoad:totalTimeRangesLoaded:timeRangeExpectedToLoad:for:)`](avassetdownloaddelegate/urlsession(__aggregateassetdownloadtask_didload_totaltimerangesloaded_timerangeexpectedtoload_for_)~413f18.md) — Tells the delegate that the aggregate download task loaded a new time range. *(deprecated)*
- [`urlSession(_:aggregateAssetDownloadTask:didCompleteFor:)`](avassetdownloaddelegate/urlsession(__aggregateassetdownloadtask_didcompletefor_)~ccfd72.md) — Tells the delegate that a child task finished downloading a media selection. *(deprecated)*

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`URLSessionDelegate`](../foundation/urlsessiondelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle session-level events, like session life cycle changes.
- [`URLSessionTaskDelegate`](../foundation/urlsessiontaskdelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events.

## See Also

### Creating a download session

- [`init(configuration:assetDownloadDelegate:delegateQueue:)`](avassetdownloadurlsession/init(configuration_assetdownloaddelegate_delegatequeue_)~4abdcf.md) — Creates a URL session to download assets.
