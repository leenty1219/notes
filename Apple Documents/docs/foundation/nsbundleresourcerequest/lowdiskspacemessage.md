---
title: "NSBundleResourceRequest.LowDiskSpaceMessage"
path: /documentation/foundation/nsbundleresourcerequest/lowdiskspacemessage
url: https://developer.apple.com/documentation/foundation/nsbundleresourcerequest/lowdiskspacemessage
kind: struct
module: Foundation
platforms: "iOS 26.0+ (deprecated 27.0), iPadOS 26.0+ (deprecated 27.0), Mac Catalyst 26.0+ (deprecated 27.0), tvOS 26.0+ (deprecated 27.0), visionOS 26.0+ (deprecated 27.0), watchOS 26.0+ (deprecated 27.0)"
---

# NSBundleResourceRequest.LowDiskSpaceMessage

*Structure*

A message the system sends when it detects the amount of available disk space getting low.

**Availability:** iOS 26.0+ (deprecated 27.0), iPadOS 26.0+ (deprecated 27.0), Mac Catalyst 26.0+ (deprecated 27.0), tvOS 26.0+ (deprecated 27.0), visionOS 26.0+ (deprecated 27.0), watchOS 26.0+ (deprecated 27.0)

```swift
struct LowDiskSpaceMessage
```

## Overview

After receiving this notification, your app should release any on-demand resources that aren’t required. Call [`endAccessingResources()`](endaccessingresources().md) to release the managed resources. If the app is in the background and the app doesn’t free up enough space, the system may terminate the app.

Observe this message with the identifier [`lowDiskSpace`](../notificationcenter/messageidentifier/lowdiskspace.md), or specify its type directly to the `addObserver(of:for:using:)` method. The [`Subject`](../notificationcenter/mainactormessage/subject.md) of this message type is [`NSBundleResourceRequest`](../nsbundleresourcerequest.md).

This message interoperates with the notification [`NSBundleResourceRequestLowDiskSpace`](../nsnotification/name-swift.struct/nsbundleresourcerequestlowdiskspace.md). The system notifies observers of the message when the [`NotificationCenter`](../notificationcenter.md) posts the notification. Similarly, the system notifies observers of the notification when it posts the message.

## Topics

### Creating a message

- [`init()`](lowdiskspacemessage/init().md) — Creates a message about the available disk space getting low. *(deprecated)*

## Relationships

### Conforms To

- [`NotificationCenter.AsyncMessage`](../notificationcenter/asyncmessage.md) — A protocol for creating types that you can post to a notification center, which posts them to an arbitrary isolation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
