---
title: "insertTimeRange(_:of:at:)"
path: /documentation/avfoundation/avmutablecomposition/inserttimerange(_:of:at:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecomposition/inserttimerange(_:of:at:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 18.0), iPadOS 4.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.7+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0), watchOS 1.0+ (deprecated 11.0)"
---

# insertTimeRange(_:of:at:)

*Instance Method*

Inserts all the tracks within a given time range of a specified asset into the composition.

**Availability:** iOS 4.0+ (deprecated 18.0), iPadOS 4.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.7+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0), watchOS 1.0+ (deprecated 11.0)

```swift
func insertTimeRange(_ timeRange: CMTimeRange, of asset: AVAsset, at startTime: CMTime) throws
```

## Parameters

- `timeRange`: The time range of the asset to be inserted.
- `asset`: An asset that contains the tracks to be inserted.
- `startTime`: The time at which the inserted tracks should be presented by the receiver.

## Discussion

This method may add new tracks to ensure that all tracks of the asset are represented in the inserted time range.

Existing content at the specified start time is pushed out by the duration of the time range.

Media data for the inserted time range is presented at its natural duration; you can scale it to a different duration using [`scaleTimeRange(_:toDuration:)`](scaletimerange(__toduration_)~662e32.md).

## See Also

### Managing time ranges

- [`removeTimeRange(_:)`](removetimerange(__)~99e34c.md) — Removes a specified time range from all tracks of the composition.
- [`scaleTimeRange(_:toDuration:)`](scaletimerange(__toduration_)~662e32.md) — Changes the duration of all tracks in a given time range.
- [`insertEmptyTimeRange(_:)`](insertemptytimerange(__)~337067.md) — Adds or extends an empty time range within all tracks of the composition.
- [`insertTimeRange(_:of:at:completionHandler:)`](inserttimerange(__of_at_completionhandler_)~74eabe.md) — Inserts all tracks of an asset for a time range into a composition. *(deprecated)*
