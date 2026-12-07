---
title: "NSMetadataQuery.DidStartGatheringMessage"
path: /documentation/foundation/nsmetadataquery/didstartgatheringmessage
url: https://developer.apple.com/documentation/foundation/nsmetadataquery/didstartgatheringmessage
kind: struct
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NSMetadataQuery.DidStartGatheringMessage

*Structure*

A message a metadata query sends when it starts the initial result-gathering phase of the query.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct DidStartGatheringMessage
```

## Overview

Observe this message with the identifier [`didStartGathering`](../notificationcenter/messageidentifier/didstartgathering.md), or specify its type directly to the `addObserver(of:for:using:)` method. The [`Subject`](../notificationcenter/mainactormessage/subject.md) of this message type is [`NSMetadataQuery`](../nsmetadataquery.md).

This message interoperates with the notification [`NSMetadataQueryDidStartGathering`](../nsnotification/name-swift.struct/nsmetadataquerydidstartgathering.md). The system notifies observers of the message when the [`NotificationCenter`](../notificationcenter.md) posts the notification. Similarly, the system notifies observers of the notification when it posts the message.

## Topics

### Creating a message

- [`init()`](didstartgatheringmessage/init().md) — Creates a message for a metadata query that is starting its initial result gathering.

## Relationships

### Conforms To

- [`NotificationCenter.AsyncMessage`](../notificationcenter/asyncmessage.md) — A protocol for creating types that you can post to a notification center, which posts them to an arbitrary isolation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Working with notification messages

- [`NSMetadataQuery.DidFinishGatheringMessage`](didfinishgatheringmessage.md) — A message a metadata query sends when it finishes the initial result-gathering phase of the query.
