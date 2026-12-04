---
title: "setActive(_:withFlags:)"
path: /documentation/avfaudio/avaudiosession/setactive(_:withflags:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/setactive(_:withflags:)
kind: method
module: AVFAudio
platforms: "Mac Catalyst 14.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)"
---

# setActive(_:withFlags:)

*Instance Method*

Activates or deactivates your app’s audio session; provides flags for use by other audio sessions.

**Availability:** Mac Catalyst 14.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)

```swift
func setActive(_ active: Bool, withFlags flags: Int) throws
```

## Parameters

- `active`: Use [`true`](../../swift/true.md) to activate your app’s audio session or [`false`](../../swift/false.md) to deactivate it.
- `flags`: A bitmapped value containing one or more flags.

## Discussion

If another app’s active audio session has higher priority than your app, and that other audio session doesn’t allow mixing with other apps, attempting to activate your audio session might fail.
