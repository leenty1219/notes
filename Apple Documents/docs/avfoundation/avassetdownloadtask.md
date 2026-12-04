---
title: "AVAssetDownloadTask"
path: /documentation/avfoundation/avassetdownloadtask
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadtask
kind: class
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 10.0+"
---

# AVAssetDownloadTask

*Class*

A URL session task that downloads a remote asset to the device for offline playback.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 10.0+

```swift
class AVAssetDownloadTask
```

## Overview

You create instances of this class by calling [`makeAssetDownloadTask(downloadConfiguration:)`](avassetdownloadurlsession/makeassetdownloadtask(downloadconfiguration_)~317a12.md) on the download session.

To play an asset while its download is in progress, reuse the [`AVURLAsset`](avurlasset.md) you supplied to the [`AVAssetDownloadConfiguration`](avassetdownloadconfiguration.md). The asset reads locally cached segments during concurrent playback when the streaming variant matches the downloading variant.

Adopt the [`AVAssetDownloadDelegate`](avassetdownloaddelegate.md) protocol to receive progress and completion callbacks. Use the inherited [`progress`](../foundation/urlsessiontask/progress.md) property for numeric download progress updates. The delegate method [`urlSession(_:assetDownloadTask:willDownloadTo:)`](avassetdownloaddelegate/urlsession(__assetdownloadtask_willdownloadto_)~4e6829.md) provides the local file URL where the system stores the asset.

> **Important**
>
> Save the local file URL the delegate provides. You need it to reconstruct the offline [`AVURLAsset`](avurlasset.md) on subsequent app launches.

To augment an existing download, initialize a new task with an [`AVURLAsset`](avurlasset.md) whose URL references the downloaded asset on disk. For example, you can add media selections that you didn’t include in the original download.

### Live Activity

To control how the system schedules downloads, set the [`isDiscretionary`](../foundation/urlsessionconfiguration/isdiscretionary.md) property on the [`URLSessionConfiguration`](../foundation/urlsessionconfiguration.md) you pass when creating the [`AVAssetDownloadURLSession`](avassetdownloadurlsession.md). Non-discretionary downloads start as soon as possible. The system defers discretionary downloads until conditions like network and battery state are favorable, and runs them silently in the background.

On supported platforms, a non-discretionary download displays a Live Activity on the Lock Screen and in the Dynamic Island that shows real-time download progress. Discretionary downloads don’t display a Live Activity.

When your app has multiple active downloads, the system aggregates them into a single Live Activity that shows combined progress. For a single active download, the activity title displays the asset title.

If any downloads in the group fail, the Live Activity transitions to a failure state after all downloads finish. A person can also cancel all active and queued downloads for your app directly from the Live Activity, which causes the tasks to fail with an error in the [`NSCocoaErrorDomain`](../foundation/nscocoaerrordomain.md) domain with code doc://com.apple.documentation/documentation/foundation/nsusercancellederror.

The Live Activity doesn’t reflect download tasks until you resume them. If you resume a task while your app runs in the background, the system might demote it to discretionary. The system queues downloads in the order you resume them.

Swift subclasses of this type must conform to [`Sendable`](../swift/sendable.md).

## Topics

### Accessing task information

- [`urlAsset`](avassetdownloadtask/urlasset.md) — The asset that this task downloads.
- [`loadedTimeRanges`](avassetdownloadtask/loadedtimeranges.md) — The time ranges of the downloaded media that are ready for playback. *(deprecated)*
- [`options`](avassetdownloadtask/options.md) — The configuration options for the task. *(deprecated)*
- [`destinationURL`](avassetdownloadtask/destinationurl.md) — The local file URL to where the task downloads the asset. *(deprecated)*

## Relationships

### Inherits From

- [`URLSessionTask`](../foundation/urlsessiontask.md) — A task, like downloading a specific resource, performed in a URL session.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`ProgressReporting`](../foundation/progressreporting.md) — An interface for objects that report progress using a single progress instance.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Asset downloading

- [Using AVFoundation to play and persist HTTP live streams](using-avfoundation-to-play-and-persist-http-live-streams.md) — Play HTTP Live Streams and persist streams on disk for offline playback using AVFoundation.
- [`AVAssetDownloadURLSession`](avassetdownloadurlsession.md) — A URL session that creates and manages asset download tasks.
- [`AVAggregateAssetDownloadTask`](avaggregateassetdownloadtask.md) — A task that downloads multiple media selections for an asset. *(deprecated)*
