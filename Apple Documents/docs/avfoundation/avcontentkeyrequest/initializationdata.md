---
title: "initializationData"
path: /documentation/avfoundation/avcontentkeyrequest/initializationdata
url: https://developer.apple.com/documentation/avfoundation/avcontentkeyrequest/initializationdata
kind: property
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# initializationData

*Instance Property*

The data used to obtain a key response.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
var initializationData: Data? { get }
```

## Discussion

This property is specific to the container and the protocol.

## See Also

### Getting content key request properties

- [`identifier`](identifier.md) — The identifier for the content key.
- [`originatingRecipient`](originatingrecipient.md) — The AVContentKeyRecipient which initiated this request, if any.
- [`canProvidePersistableContentKey`](canprovidepersistablecontentkey.md) — The content key request used to create a persistable content key or respond to a previous request with a persistable content key.
- [`error`](error.md) — The error description for a failed key request.
- [`renewsExpiringResponseData`](renewsexpiringresponsedata.md) — A Boolean value that indicates whether the content key request renews previously provided response data.
- [`status`](status-swift.property.md) — The current state of the content key request.
- [`AVContentKeyRequest.Status`](status-swift.enum.md) — The status for a content key request.
