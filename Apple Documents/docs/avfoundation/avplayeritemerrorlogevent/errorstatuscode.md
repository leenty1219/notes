---
title: "errorStatusCode"
path: /documentation/avfoundation/avplayeritemerrorlogevent/errorstatuscode
url: https://developer.apple.com/documentation/avfoundation/avplayeritemerrorlogevent/errorstatuscode
kind: property
module: AVFoundation
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# errorStatusCode

*Instance Property*

A unique error code identifier.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var errorStatusCode: Int { get }
```

## Discussion

The property corresponds to “status”.

## See Also

### Getting information about the event

- [`date`](date.md) — The date and time when the error occurred.
- [`uri`](uri.md) — The URI of the playback item that had an error.
- [`serverAddress`](serveraddress.md) — The IP address of the server that was the source of the error.
- [`playbackSessionID`](playbacksessionid.md) — A GUID that identifies the playback session that had an error.
- [`errorDomain`](errordomain.md) — The domain of the error.
- [`errorComment`](errorcomment.md) — A description of the error encountered.
- [`allHTTPResponseHeaderFields`](allhttpresponseheaderfields.md) — The HTTP header fields the server returns.
