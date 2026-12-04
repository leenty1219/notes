---
title: "numberOfBytesTransferred"
path: /documentation/avfoundation/avplayeritemaccesslogevent/numberofbytestransferred
url: https://developer.apple.com/documentation/avfoundation/avplayeritemaccesslogevent/numberofbytestransferred
kind: property
module: AVFoundation
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# numberOfBytesTransferred

*Instance Property*

The accumulated number of bytes transferred by the item.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var numberOfBytesTransferred: Int64 { get }
```

## Discussion

The property corresponds to “bytes”.

The value of this property is negative if unknown.

This property is not compatible with key-value observing.

## See Also

### Getting server-related log events

- [`uri`](uri.md) — The URI of the playback item.
- [`serverAddress`](serveraddress.md) — The IP address of the server that was the source of the last delivered media segment.
- [`numberOfServerAddressChanges`](numberofserveraddresschanges.md) — A count of changes to the server address over the last uninterrupted period of playback.
- [`mediaRequestsWWAN`](mediarequestswwan.md) — The number of network read requests over a WWAN.
- [`transferDuration`](transferduration.md) — The accumulated duration, in seconds, of active network transfer of bytes.
- [`numberOfMediaRequests`](numberofmediarequests.md) — The number of media read requests from the server to this client.
