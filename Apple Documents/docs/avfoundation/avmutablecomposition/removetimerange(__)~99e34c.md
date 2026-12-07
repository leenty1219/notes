---
title: "removeTimeRange(_:)"
path: /documentation/avfoundation/avmutablecomposition/removetimerange(_:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecomposition/removetimerange(_:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# removeTimeRange(_:)

*Instance Method*

Removes a specified time range from all tracks of the composition.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func removeTimeRange(_ timeRange: CMTimeRange)
```

## Parameters

- `timeRange`: The time range to remove.

## Discussion

After removing, existing content after the time range moves forward in the composition timeline.

Removing a time range doesn’t remove any existing tracks from the composition, even if removing it results in an empty track. Instead, it removes or truncates track segments that intersect with the time range.

## See Also

### Managing time ranges

- [`scaleTimeRange(_:toDuration:)`](scaletimerange(__toduration_)~662e32.md) — Changes the duration of all tracks in a given time range.
- [`insertEmptyTimeRange(_:)`](insertemptytimerange(__)~337067.md) — Adds or extends an empty time range within all tracks of the composition.
- [`insertTimeRange(_:of:at:completionHandler:)`](inserttimerange(__of_at_completionhandler_)~74eabe.md) — Inserts all tracks of an asset for a time range into a composition. *(deprecated)*
- [`insertTimeRange(_:of:at:)`](inserttimerange(__of_at_)~73f6ab.md) — Inserts all the tracks within a given time range of a specified asset into the composition. *(deprecated)*
