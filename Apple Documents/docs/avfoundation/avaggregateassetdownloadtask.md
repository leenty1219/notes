---
title: "AVAggregateAssetDownloadTask"
path: /documentation/avfoundation/avaggregateassetdownloadtask
url: https://developer.apple.com/documentation/avfoundation/avaggregateassetdownloadtask
kind: class
module: AVFoundation
platforms: "iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# AVAggregateAssetDownloadTask

*Class*

A task that downloads multiple media selections for an asset.

**Availability:** iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
class AVAggregateAssetDownloadTask
```

## Topics

### Accessing the asset

- [`urlAsset`](avaggregateassetdownloadtask/urlasset.md) — The asset the parent task downloads. *(deprecated)*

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
- [`AVAssetDownloadTask`](avassetdownloadtask.md) — A URL session task that downloads a remote asset to the device for offline playback.
