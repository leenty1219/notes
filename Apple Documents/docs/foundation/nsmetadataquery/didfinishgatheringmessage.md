---
title: "NSMetadataQuery.DidFinishGatheringMessage"
path: /documentation/foundation/nsmetadataquery/didfinishgatheringmessage
url: https://developer.apple.com/documentation/foundation/nsmetadataquery/didfinishgatheringmessage
kind: struct
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NSMetadataQuery.DidFinishGatheringMessage

*Structure*

A message a metadata query sends when it finishes the initial result-gathering phase of the query.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct DidFinishGatheringMessage
```

## Overview

Observe this message with the identifier [`didFinishGathering`](../notificationcenter/messageidentifier/didfinishgathering.md), or specify its type directly to the `addObserver(of:for:using:)` method. The [`Subject`](../notificationcenter/mainactormessage/subject.md) of this message type is [`NSMetadataQuery`](../nsmetadataquery.md).

This message interoperates with the notification [`NSMetadataQueryDidFinishGathering`](../nsnotification/name-swift.struct/nsmetadataquerydidfinishgathering.md). The system notifies observers of the message when the [`NotificationCenter`](../notificationcenter.md) posts the notification. Similarly, the system notifies observers of the notification when it posts the message.

## Topics

### Creating a message

- [`init()`](didfinishgatheringmessage/init().md) — Creates a message for a metadata query that finished its initial result gathering.

## Relationships

### Conforms To

- [`NotificationCenter.AsyncMessage`](../notificationcenter/asyncmessage.md) — A protocol for creating types that you can post to a notification center, which posts them to an arbitrary isolation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Working with notification messages

- [`NSMetadataQuery.DidStartGatheringMessage`](didstartgatheringmessage.md) — A message a metadata query sends when it starts the initial result-gathering phase of the query.
