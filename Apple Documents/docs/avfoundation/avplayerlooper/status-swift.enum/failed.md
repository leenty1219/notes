---
title: "AVPlayerLooper.Status.failed"
path: /documentation/avfoundation/avplayerlooper/status-swift.enum/failed
url: https://developer.apple.com/documentation/avfoundation/avplayerlooper/status-swift.enum/failed
kind: case
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# AVPlayerLooper.Status.failed

*Case*

The looper isn’t able to perform looping playback due to an error.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
case failed
```

## Discussion

Examine the looper’s [`error`](../error.md) property to determine the cause of the failure.

## See Also

### Status values

- [`AVPlayerLooper.Status.unknown`](unknown.md) — The status isn’t known.
- [`AVPlayerLooper.Status.ready`](ready.md) — The looper is ready to perform looping playback.
- [`AVPlayerLooper.Status.cancelled`](cancelled.md) — The app canceled looping on the player.
