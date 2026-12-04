---
title: "CFWriteStreamClientCallBack"
path: /documentation/corefoundation/cfwritestreamclientcallback
url: https://developer.apple.com/documentation/corefoundation/cfwritestreamclientcallback
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFWriteStreamClientCallBack

*Type Alias*

Callback invoked when certain types of activity takes place on a writable stream.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFWriteStreamClientCallBack = (CFWriteStream?, CFStreamEventType, UnsafeMutableRawPointer?) -> Void
```

## Parameters

- `stream`: The stream that experienced the event `eventType`.
- `eventType`: The event that caused the callback to be called. The possible events are listed in [`CFStreamEventType`](cfstreameventtype.md).
- `clientCallBackInfo`: The `info` member of the [`CFStreamClientContext`](cfstreamclientcontext.md) structure that was used when setting the client for `stream`.

## Discussion

This callback is called only for the events requested when setting the client with [`CFWriteStreamSetClient(_:_:_:_:)`](cfwritestreamsetclient(________)~8dff37.md).
