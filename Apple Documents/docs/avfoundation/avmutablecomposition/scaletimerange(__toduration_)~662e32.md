---
title: "scaleTimeRange(_:toDuration:)"
path: /documentation/avfoundation/avmutablecomposition/scaletimerange(_:toduration:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecomposition/scaletimerange(_:toduration:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# scaleTimeRange(_:toDuration:)

*Instance Method*

Changes the duration of all tracks in a given time range.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func scaleTimeRange(_ timeRange: CMTimeRange, toDuration duration: CMTime)
```

## Parameters

- `timeRange`: The time range of the composition to scale.
- `duration`: The new time range duration.

## Discussion

A composition presents each track segment affected by the scaling operation at a rate equal to `source.duration / target.duration` of its resulting time mapping.

## See Also

### Managing time ranges

- [`removeTimeRange(_:)`](removetimerange(__)~99e34c.md) — Removes a specified time range from all tracks of the composition.
- [`insertEmptyTimeRange(_:)`](insertemptytimerange(__)~337067.md) — Adds or extends an empty time range within all tracks of the composition.
- [`insertTimeRange(_:of:at:completionHandler:)`](inserttimerange(__of_at_completionhandler_)~74eabe.md) — Inserts all tracks of an asset for a time range into a composition. *(deprecated)*
- [`insertTimeRange(_:of:at:)`](inserttimerange(__of_at_)~73f6ab.md) — Inserts all the tracks within a given time range of a specified asset into the composition. *(deprecated)*
