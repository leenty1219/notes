---
title: "error"
path: /documentation/avfoundation/avplayer/error
url: https://developer.apple.com/documentation/avfoundation/avplayer/error
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# error

*Instance Property*

An error that caused a failure.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated var error: (any Error)? { get }
```

## Discussion

By default, this value is `nil`. If a player reaches a [`AVPlayer.Status.failed`](status-swift.enum/failed.md), the system populates this value with an error that describes the failure.

## See Also

### Determining player readiness

- [`status`](status-swift.property.md) — A value that indicates the readiness of a player object for playback.
- [`AVPlayer.Status`](status-swift.enum.md) — Status values that indicate whether a player can successfully play media.
