---
title: "renewsExpiringResponseData"
path: /documentation/avfoundation/avcontentkeyrequest/renewsexpiringresponsedata
url: https://developer.apple.com/documentation/avfoundation/avcontentkeyrequest/renewsexpiringresponsedata
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# renewsExpiringResponseData

*Instance Property*

A Boolean value that indicates whether the content key request renews previously provided response data.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var renewsExpiringResponseData: Bool { get }
```

## Discussion

The value of this property is `YES` if the request renews previously provided response data that is expiring or has already expired.

## See Also

### Getting content key request properties

- [`identifier`](identifier.md) — The identifier for the content key.
- [`originatingRecipient`](originatingrecipient.md) — The AVContentKeyRecipient which initiated this request, if any.
- [`canProvidePersistableContentKey`](canprovidepersistablecontentkey.md) — The content key request used to create a persistable content key or respond to a previous request with a persistable content key.
- [`error`](error.md) — The error description for a failed key request.
- [`initializationData`](initializationdata.md) — The data used to obtain a key response.
- [`status`](status-swift.property.md) — The current state of the content key request.
- [`AVContentKeyRequest.Status`](status-swift.enum.md) — The status for a content key request.
