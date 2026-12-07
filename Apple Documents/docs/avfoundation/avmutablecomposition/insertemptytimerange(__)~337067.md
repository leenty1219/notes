---
title: "insertEmptyTimeRange(_:)"
path: /documentation/avfoundation/avmutablecomposition/insertemptytimerange(_:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecomposition/insertemptytimerange(_:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# insertEmptyTimeRange(_:)

*Instance Method*

Adds or extends an empty time range within all tracks of the composition.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func insertEmptyTimeRange(_ timeRange: CMTimeRange)
```

## Parameters

- `timeRange`: The empty time range to insert.

## Discussion

Inserting an empty time range pushes out existing content by the time range’s duration. Use this method to reserve a time range in the composition for a subsequently created track to present its media.

## See Also

### Managing time ranges

- [`removeTimeRange(_:)`](removetimerange(__)~99e34c.md) — Removes a specified time range from all tracks of the composition.
- [`scaleTimeRange(_:toDuration:)`](scaletimerange(__toduration_)~662e32.md) — Changes the duration of all tracks in a given time range.
- [`insertTimeRange(_:of:at:completionHandler:)`](inserttimerange(__of_at_completionhandler_)~74eabe.md) — Inserts all tracks of an asset for a time range into a composition. *(deprecated)*
- [`insertTimeRange(_:of:at:)`](inserttimerange(__of_at_)~73f6ab.md) — Inserts all the tracks within a given time range of a specified asset into the composition. *(deprecated)*
