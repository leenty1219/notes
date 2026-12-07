---
title: "CFWriteStreamOpen(_:)"
path: /documentation/corefoundation/cfwritestreamopen(_:)
url: https://developer.apple.com/documentation/corefoundation/cfwritestreamopen(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFWriteStreamOpen(_:)

*Function*

Opens a stream for writing.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFWriteStreamOpen(_ stream: CFWriteStream!) -> Bool
```

## Parameters

- `stream`: The stream to open.

## Return Value

`true` if `stream` was successfully opened, `false` otherwise. If `stream` is not in the [`CFStreamStatus.notOpen`](cfstreamstatus/notopen.md) state, this function returns `false`.

## Discussion

Opening a stream causes it to reserve all the system resources it requires. If the stream can open in the background without blocking, this function always returns `true`. To learn when a background open operation completes, you can either schedule the stream into a run loop with [`CFWriteStreamScheduleWithRunLoop(_:_:_:)`](cfwritestreamschedulewithrunloop(______)~b820fe.md) and wait for the stream’s client (set with [`CFWriteStreamSetClient(_:_:_:_:)`](cfwritestreamsetclient(________)~8dff37.md)) to be notified or you can poll the stream using [`CFWriteStreamGetStatus(_:)`](cfwritestreamgetstatus(__)~2b45e4.md), waiting for a status of [`CFStreamStatus.open`](cfstreamstatus/open.md) or [`CFStreamStatus.error`](cfstreamstatus/error.md).

## See Also

### Opening and Closing a Stream

- [`CFWriteStreamClose(_:)`](cfwritestreamclose(__)~41b3a8.md) — Closes a writable stream.
