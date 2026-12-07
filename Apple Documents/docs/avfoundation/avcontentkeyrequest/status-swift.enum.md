---
title: "AVContentKeyRequest.Status"
path: /documentation/avfoundation/avcontentkeyrequest/status-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avcontentkeyrequest/status-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# AVContentKeyRequest.Status

*Enumeration*

The status for a content key request.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
enum Status
```

## Topics

### Request status

- [`AVContentKeyRequest.Status.cancelled`](status-swift.enum/cancelled.md) — The key request was canceled.
- [`AVContentKeyRequest.Status.failed`](status-swift.enum/failed.md) — The key request failed.
- [`AVContentKeyRequest.Status.receivedResponse`](status-swift.enum/receivedresponse.md) — The key request was received, and the key is in use.
- [`AVContentKeyRequest.Status.renewed`](status-swift.enum/renewed.md) — The key request was renewed.
- [`AVContentKeyRequest.Status.requestingResponse`](status-swift.enum/requestingresponse.md) — The key request was just created.
- [`AVContentKeyRequest.Status.retried`](status-swift.enum/retried.md) — The key request was retried.

### Initializers

- [`init(rawValue:)`](status-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting content key request properties

- [`identifier`](identifier.md) — The identifier for the content key.
- [`originatingRecipient`](originatingrecipient.md) — The AVContentKeyRecipient which initiated this request, if any.
- [`canProvidePersistableContentKey`](canprovidepersistablecontentkey.md) — The content key request used to create a persistable content key or respond to a previous request with a persistable content key.
- [`error`](error.md) — The error description for a failed key request.
- [`initializationData`](initializationdata.md) — The data used to obtain a key response.
- [`renewsExpiringResponseData`](renewsexpiringresponsedata.md) — A Boolean value that indicates whether the content key request renews previously provided response data.
- [`status`](status-swift.property.md) — The current state of the content key request.
