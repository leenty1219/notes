---
title: "mediaPlayingPaused()"
path: /documentation/foundation/nsextensioncontext/mediaplayingpaused()
url: https://developer.apple.com/documentation/foundation/nsextensioncontext/mediaplayingpaused()
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# mediaPlayingPaused()

*Instance Method*

Tells the system that the Notification Content app extension stopped playing a media file.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
func mediaPlayingPaused()
```

## Discussion

In your Notification Content app extension code, call this method when you programmatically stop playing a media file. When called, the system updates the appearance of the media playback button displayed in the notification content extension’s interface. For more information about implementing a notification content extension, see [`UNNotificationContentExtension`](../../usernotificationsui/unnotificationcontentextension.md).

## See Also

### Controlling media playback in notification content extensions

- [`mediaPlayingStarted()`](mediaplayingstarted().md) — Tells the system that the Notification Content app extension began playing a media file.
