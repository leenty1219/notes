---
title: "date"
path: /documentation/avfoundation/avplayeritemerrorlogevent/date
url: https://developer.apple.com/documentation/avfoundation/avplayeritemerrorlogevent/date
kind: property
module: AVFoundation
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# date

*Instance Property*

The date and time when the error occurred.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var date: Date? { get }
```

## Discussion

The property corresponds to “date”.

The value of this property may be `nil` if the date is unknown.

## See Also

### Getting information about the event

- [`uri`](uri.md) — The URI of the playback item that had an error.
- [`serverAddress`](serveraddress.md) — The IP address of the server that was the source of the error.
- [`playbackSessionID`](playbacksessionid.md) — A GUID that identifies the playback session that had an error.
- [`errorStatusCode`](errorstatuscode.md) — A unique error code identifier.
- [`errorDomain`](errordomain.md) — The domain of the error.
- [`errorComment`](errorcomment.md) — A description of the error encountered.
- [`allHTTPResponseHeaderFields`](allhttpresponseheaderfields.md) — The HTTP header fields the server returns.
