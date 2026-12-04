---
title: "currentTime()"
path: /documentation/avfoundation/avplayeritem/currenttime()
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/currenttime()
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# currentTime()

*Instance Method*

Returns the current time of the item.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
nonisolated func currentTime() -> CMTime
```

## Return Value

The current time of the item.

## Mentioned in

- [Controlling the transport behavior of a player](../controlling-the-transport-behavior-of-a-player.md)

## See Also

### Accessing timing information

- [`currentDate()`](currentdate().md) — Returns the current time of the item as a date.
- [`duration`](duration.md) — The duration of the item.
- [`timebase`](timebase.md) — The timebase information for the item.
