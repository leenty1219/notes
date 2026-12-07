---
title: "remove(_:)"
path: /documentation/avfoundation/avplayeritem/remove(_:)-29iuz
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/remove(_:)-29iuz
kind: method
module: AVFoundation
platforms: "iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.11.3+, tvOS 9.2+, visionOS 1.0+, watchOS 2.3+"
---

# remove(_:)

*Instance Method*

Removes the specified media data collector from the player item’s collection of media collectors.

**Availability:** iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.11.3+, tvOS 9.2+, visionOS 1.0+, watchOS 2.3+

```swift
nonisolated func remove(_ collector: AVPlayerItemMediaDataCollector)
```

## Parameters

- `collector`: The instance of [`AVPlayerItemMediaDataCollector`](../avplayeritemmediadatacollector.md) to remove.

## See Also

### Managing player item data collectors

- [`mediaDataCollectors`](mediadatacollectors.md) — The collection of associated media data collectors.
- [`add(_:)`](add(__)-9l3to~1c3993.md) — Adds the specified media data collector to the player item’s collection of media collectors.
