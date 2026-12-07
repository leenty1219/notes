---
title: "CFReadStreamOpen(_:)"
path: /documentation/corefoundation/cfreadstreamopen(_:)
url: https://developer.apple.com/documentation/corefoundation/cfreadstreamopen(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFReadStreamOpen(_:)

*Function*

Opens a stream for reading.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFReadStreamOpen(_ stream: CFReadStream!) -> Bool
```

## Parameters

- `stream`: The stream to open.

## Return Value

`TRUE` if `stream` was successfully opened, `FALSE` otherwise. If `stream` is not in the [`CFStreamStatus.notOpen`](cfstreamstatus/notopen.md) state, this function returns `FALSE`.

## Discussion

Opening a stream causes it to reserve all the system resources it requires. If the stream can open in the background without blocking, this function always returns `true`. To learn when a background open operation completes, you can either schedule the stream into a run loop with [`CFReadStreamScheduleWithRunLoop(_:_:_:)`](cfreadstreamschedulewithrunloop(______)~cb3b74.md) and wait for the stream’s client (set with [`CFReadStreamSetClient(_:_:_:_:)`](cfreadstreamsetclient(________)~2bbc00.md)) to be notified or you can poll the stream using [`CFReadStreamGetStatus(_:)`](cfreadstreamgetstatus(__)~8f5411.md), waiting for a status of [`CFStreamStatus.open`](cfstreamstatus/open.md) or [`CFStreamStatus.error`](cfstreamstatus/error.md).

You do not need to wait until a stream has finished opening in the background before calling the [`CFReadStreamRead(_:_:_:)`](cfreadstreamread(______)~cfcc89.md) function. The read operation will simply block until the open has completed.

## See Also

### Opening and Closing a Read Stream

- [`CFReadStreamClose(_:)`](cfreadstreamclose(__)~6bc902.md) — Closes a readable stream.
