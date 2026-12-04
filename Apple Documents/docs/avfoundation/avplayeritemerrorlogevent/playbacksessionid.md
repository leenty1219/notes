---
title: "playbackSessionID"
path: /documentation/avfoundation/avplayeritemerrorlogevent/playbacksessionid
url: https://developer.apple.com/documentation/avfoundation/avplayeritemerrorlogevent/playbacksessionid
kind: property
module: AVFoundation
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# playbackSessionID

*Instance Property*

A GUID that identifies the playback session that had an error.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var playbackSessionID: String? { get }
```

## Discussion

The property corresponds to “cs-guid”.

The value of this property is used in HTTP requests, and may be `nil` if the GUID is unknown.

## See Also

### Getting information about the event

- [`date`](date.md) — The date and time when the error occurred.
- [`uri`](uri.md) — The URI of the playback item that had an error.
- [`serverAddress`](serveraddress.md) — The IP address of the server that was the source of the error.
- [`errorStatusCode`](errorstatuscode.md) — A unique error code identifier.
- [`errorDomain`](errordomain.md) — The domain of the error.
- [`errorComment`](errorcomment.md) — A description of the error encountered.
- [`allHTTPResponseHeaderFields`](allhttpresponseheaderfields.md) — The HTTP header fields the server returns.
