---
title: "currentDate()"
path: /documentation/avfoundation/avplayeritem/currentdate()
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/currentdate()
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# currentDate()

*Instance Method*

Returns the current time of the item as a date.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
nonisolated func currentDate() -> Date?
```

## Return Value

The current time of the item as a date, or `nil` if there isn’t a mapped date for the item.

## Discussion

The system calculates this value from the `EXT-X-PROGRAM-DATE-TIME` tag.

## See Also

### Accessing timing information

- [`currentTime()`](currenttime().md) — Returns the current time of the item.
- [`duration`](duration.md) — The duration of the item.
- [`timebase`](timebase.md) — The timebase information for the item.
