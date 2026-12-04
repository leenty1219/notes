---
title: "NSCoreDataCoreSpotlightDelegate.IndexDidUpdateMessage"
path: /documentation/coredata/nscoredatacorespotlightdelegate/indexdidupdatemessage
url: https://developer.apple.com/documentation/coredata/nscoredatacorespotlightdelegate/indexdidupdatemessage
kind: struct
module: Core Data
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS"
---

# NSCoreDataCoreSpotlightDelegate.IndexDidUpdateMessage

*Structure*

Posted when the Core Spotlight index is updated on a private queue.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS

```swift
struct IndexDidUpdateMessage
```

## Topics

### Instance Properties

- [`historyToken`](indexdidupdatemessage/historytoken.md) — The persistent history token representing the index state.
- [`storeUUID`](indexdidupdatemessage/storeuuid.md) — The UUID of the store that was indexed.

## Relationships

### Conforms To

- [`NotificationCenter.AsyncMessage`](../../foundation/notificationcenter/asyncmessage.md) — A protocol for creating types that you can post to a notification center, which posts them to an arbitrary isolation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
