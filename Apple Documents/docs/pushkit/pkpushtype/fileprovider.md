---
title: "fileProvider"
path: /documentation/pushkit/pkpushtype/fileprovider
url: https://developer.apple.com/documentation/pushkit/pkpushtype/fileprovider
kind: property
module: PushKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 11.0+, macOS 10.15+, visionOS 1.0+"
---

# fileProvider

*Type Property*

A push type for file provider updates.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 11.0+, macOS 10.15+, visionOS 1.0+

```swift
static let fileProvider: PKPushType
```

## Discussion

Use file provider notifications to update your File Provider extension’s content from your server. For more information, see [Tracking Your File Provider’s Changes](../../fileprovider/tracking-your-file-provider-s-changes.md).

## See Also

### Notification Types

- [`complication`](complication.md) — A push type for watchOS complications. *(deprecated)*
- [`voIP`](voip.md) — A push type for Voice-over-IP (VoIP) call invitations.
