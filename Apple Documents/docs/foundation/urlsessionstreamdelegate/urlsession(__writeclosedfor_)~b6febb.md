---
title: "urlSession(_:writeClosedFor:)"
path: /documentation/foundation/urlsessionstreamdelegate/urlsession(_:writeclosedfor:)
url: https://developer.apple.com/documentation/foundation/urlsessionstreamdelegate/urlsession(_:writeclosedfor:)
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# urlSession(_:writeClosedFor:)

*Instance Method*

Tells the delegate that the write side of the underlying socket has been closed.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func urlSession(_ session: URLSession, writeClosedFor streamTask: URLSessionStreamTask)
```

## Parameters

- `session`: The session containing the stream task that closed writes.
- `streamTask`: The stream task that closed writes.

## Discussion

This method may be called even if no writes are currently in progress.

## See Also

### Handling closing events

- [`urlSession(_:readClosedFor:)`](urlsession(__readclosedfor_)~e75013.md) — Tells the delegate that the read side of the underlying socket has been closed.
