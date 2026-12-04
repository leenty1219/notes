---
title: "lowDiskSpace"
path: /documentation/foundation/notificationcenter/messageidentifier/lowdiskspace
url: https://developer.apple.com/documentation/foundation/notificationcenter/messageidentifier/lowdiskspace
kind: property
module: Foundation
platforms: "iOS 26.0+ (deprecated 27.0), iPadOS 26.0+ (deprecated 27.0), Mac Catalyst 26.0+ (deprecated 27.0), tvOS 26.0+ (deprecated 27.0), visionOS 26.0+ (deprecated 27.0), watchOS 26.0+ (deprecated 27.0)"
---

# lowDiskSpace

*Type Property*

An identifier for a message about the available disk space getting low.

**Availability:** iOS 26.0+ (deprecated 27.0), iPadOS 26.0+ (deprecated 27.0), Mac Catalyst 26.0+ (deprecated 27.0), tvOS 26.0+ (deprecated 27.0), visionOS 26.0+ (deprecated 27.0), watchOS 26.0+ (deprecated 27.0)

```swift
static var lowDiskSpace: NotificationCenter.BaseMessageIdentifier<NSBundleResourceRequest.LowDiskSpaceMessage> { get }
```

## Discussion

Use this identifier with [`NotificationCenter`](../../notificationcenter.md)’s `addObserver(of:for:using:)` or `messages(of:for:bufferSize:)` methods to observe messages of type [`NSBundleResourceRequest.LowDiskSpaceMessage`](../../nsbundleresourcerequest/lowdiskspacemessage.md).
