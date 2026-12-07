---
title: "didStartGathering"
path: /documentation/foundation/notificationcenter/messageidentifier/didstartgathering
url: https://developer.apple.com/documentation/foundation/notificationcenter/messageidentifier/didstartgathering
kind: property
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# didStartGathering

*Type Property*

An identifier for a message about a metadata query that is starting its initial result gathering.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static var didStartGathering: NotificationCenter.BaseMessageIdentifier<NSMetadataQuery.DidStartGatheringMessage> { get }
```

## Discussion

Use this identifier with [`NotificationCenter`](../../notificationcenter.md)’s `addObserver(of:for:using:)` or `messages(of:for:bufferSize:)` methods to observe messages of type [`NSMetadataQuery.DidStartGatheringMessage`](../../nsmetadataquery/didstartgatheringmessage.md).

## See Also

### Identifying metadata query messages

- [`didFinishGathering`](didfinishgathering.md) — An identifier for a message about a metadata query that finished its initial result gathering.
