---
title: "transferDuration"
path: /documentation/avfoundation/avplayeritemaccesslogevent/transferduration
url: https://developer.apple.com/documentation/avfoundation/avplayeritemaccesslogevent/transferduration
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# transferDuration

*Instance Property*

The accumulated duration, in seconds, of active network transfer of bytes.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var transferDuration: TimeInterval { get }
```

## Discussion

The value of the property is negative if unknown.

Corresponds to “c-transfer-duration”.

This property is not compatible with key-value observing.

## See Also

### Getting server-related log events

- [`uri`](uri.md) — The URI of the playback item.
- [`serverAddress`](serveraddress.md) — The IP address of the server that was the source of the last delivered media segment.
- [`numberOfServerAddressChanges`](numberofserveraddresschanges.md) — A count of changes to the server address over the last uninterrupted period of playback.
- [`mediaRequestsWWAN`](mediarequestswwan.md) — The number of network read requests over a WWAN.
- [`numberOfBytesTransferred`](numberofbytestransferred.md) — The accumulated number of bytes transferred by the item.
- [`numberOfMediaRequests`](numberofmediarequests.md) — The number of media read requests from the server to this client.
