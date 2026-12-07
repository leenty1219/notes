---
title: "insertTimeRange(_:of:at:completionHandler:)"
path: /documentation/avfoundation/avmutablecomposition/inserttimerange(_:of:at:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecomposition/inserttimerange(_:of:at:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 16.0+ (deprecated 18.0), iPadOS 16.0+ (deprecated 18.0), Mac Catalyst 16.0+ (deprecated 18.0), macOS 13.0+ (deprecated 15.0), tvOS 16.0+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0), watchOS 9.0+ (deprecated 11.0)"
---

# insertTimeRange(_:of:at:completionHandler:)

*Instance Method*

Inserts all tracks of an asset for a time range into a composition.

**Availability:** iOS 16.0+ (deprecated 18.0), iPadOS 16.0+ (deprecated 18.0), Mac Catalyst 16.0+ (deprecated 18.0), macOS 13.0+ (deprecated 15.0), tvOS 16.0+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0), watchOS 9.0+ (deprecated 11.0)

```swift
func insertTimeRange(_ timeRange: CMTimeRange, of asset: AVAsset, at startTime: CMTime, completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```

## Parameters

- `timeRange`: The time range of the asset’s tracks to insert into the composition.
- `asset`: The source asset that contains the tracks to insert.
- `startTime`: A time in the composition to present the inserted tracks.
- `completionHandler`: A callback the system invokes when the insertion is complete. If an error occurs, the system passes the callback an error object that describes the failure.

## Discussion

If necessary, a composition adds new tracks to ensure that it inserts all tracks in the source asset for the time range. Inserting a time range pushes out existing content at the specified start time by the time range’s duration.

The composition presents the media data for the inserted time range at its natural duration and rate. You can scale it to a different duration, which changes the presentation rate, by calling [`scaleTimeRange(_:toDuration:)`](scaletimerange(__toduration_)~662e32.md).

## See Also

### Managing time ranges

- [`removeTimeRange(_:)`](removetimerange(__)~99e34c.md) — Removes a specified time range from all tracks of the composition.
- [`scaleTimeRange(_:toDuration:)`](scaletimerange(__toduration_)~662e32.md) — Changes the duration of all tracks in a given time range.
- [`insertEmptyTimeRange(_:)`](insertemptytimerange(__)~337067.md) — Adds or extends an empty time range within all tracks of the composition.
- [`insertTimeRange(_:of:at:)`](inserttimerange(__of_at_)~73f6ab.md) — Inserts all the tracks within a given time range of a specified asset into the composition. *(deprecated)*
