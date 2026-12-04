---
title: "urlSession(_:readClosedFor:)"
path: /documentation/foundation/urlsessionstreamdelegate/urlsession(_:readclosedfor:)
url: https://developer.apple.com/documentation/foundation/urlsessionstreamdelegate/urlsession(_:readclosedfor:)
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# urlSession(_:readClosedFor:)

*Instance Method*

Tells the delegate that the read side of the underlying socket has been closed.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func urlSession(_ session: URLSession, readClosedFor streamTask: URLSessionStreamTask)
```

## Parameters

- `session`: The session containing the stream task that closed reads.
- `streamTask`: The stream task that closed reads.

## Discussion

This method may be called even if no reads are currently in progress. This method does not indicate that the stream reached end-of-file (EOF), such that no more data can be read.

## See Also

### Handling closing events

- [`urlSession(_:writeClosedFor:)`](urlsession(__writeclosedfor_)~b6febb.md) — Tells the delegate that the write side of the underlying socket has been closed.
