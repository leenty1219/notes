---
title: "serverAddress"
path: /documentation/avfoundation/avplayeritemerrorlogevent/serveraddress
url: https://developer.apple.com/documentation/avfoundation/avplayeritemerrorlogevent/serveraddress
kind: property
module: AVFoundation
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# serverAddress

*Instance Property*

The IP address of the server that was the source of the error.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var serverAddress: String? { get }
```

## Discussion

The property corresponds to “s-ip”.

The value of this property can be either an IPv4 or IPv6 address, and may be `nil` if the address is unknown.

## See Also

### Getting information about the event

- [`date`](date.md) — The date and time when the error occurred.
- [`uri`](uri.md) — The URI of the playback item that had an error.
- [`playbackSessionID`](playbacksessionid.md) — A GUID that identifies the playback session that had an error.
- [`errorStatusCode`](errorstatuscode.md) — A unique error code identifier.
- [`errorDomain`](errordomain.md) — The domain of the error.
- [`errorComment`](errorcomment.md) — A description of the error encountered.
- [`allHTTPResponseHeaderFields`](allhttpresponseheaderfields.md) — The HTTP header fields the server returns.
