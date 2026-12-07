---
title: "CFReadStreamClientCallBack"
path: /documentation/corefoundation/cfreadstreamclientcallback
url: https://developer.apple.com/documentation/corefoundation/cfreadstreamclientcallback
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFReadStreamClientCallBack

*Type Alias*

Callback invoked when certain types of activity takes place on a readable stream.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFReadStreamClientCallBack = (CFReadStream?, CFStreamEventType, UnsafeMutableRawPointer?) -> Void
```

## Parameters

- `stream`: The stream that experienced the event `eventType`.
- `eventType`: The event that caused the callback to be called. The possible events are listed in [`CFStreamEventType`](cfstreameventtype.md).
- `clientCallBackInfo`: The `info` member of the [`CFStreamClientContext`](cfstreamclientcontext.md) structure that was used when setting the client for `stream`.

## Discussion

This callback is called only for the events requested when setting the client with [`CFReadStreamSetClient(_:_:_:_:)`](cfreadstreamsetclient(________)~2bbc00.md).
