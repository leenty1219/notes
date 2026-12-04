---
title: "acceptConnectionInBackgroundAndNotify(forModes:)"
path: /documentation/foundation/filehandle/acceptconnectioninbackgroundandnotify(formodes:)
url: https://developer.apple.com/documentation/foundation/filehandle/acceptconnectioninbackgroundandnotify(formodes:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# acceptConnectionInBackgroundAndNotify(forModes:)

*Instance Method*

Accepts a socket connection (for stream-type sockets only) in the background and creates a file handle for the “near” (client) end of the communications channel.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func acceptConnectionInBackgroundAndNotify(forModes modes: [RunLoop.Mode]?)
```

## Parameters

- `modes`: The runloop modes in which the connection accepted notification can be posted.

## Discussion

See [`acceptConnectionInBackgroundAndNotify()`](acceptconnectioninbackgroundandnotify().md) for details of how this method operates. This method differs from [`acceptConnectionInBackgroundAndNotify()`](acceptconnectioninbackgroundandnotify().md) in that `modes` specifies the run-loop mode (or modes) in which [`NSFileHandleConnectionAccepted`](../nsnotification/name-swift.struct/nsfilehandleconnectionaccepted.md) can be posted.

You must call this method from a thread that has an active run loop.

## See Also

### Related Documentation

- [`enqueue(_:postingStyle:coalesceMask:forModes:)`](../notificationqueue/enqueue(__postingstyle_coalescemask_formodes_)~88b4c6.md) — Adds a notification to the notification queue with a specified posting style, criteria for coalescing, and run loop mode.

### Reading asynchronously with notifications

- [`acceptConnectionInBackgroundAndNotify()`](acceptconnectioninbackgroundandnotify().md) — Accepts a socket connection (for stream-type sockets only) in the background and creates a file handle for the “near” (client) end of the communications channel.
- [`readInBackgroundAndNotify()`](readinbackgroundandnotify().md) — Reads from the file or communications channel in the background and posts a notification when finished.
- [`readInBackgroundAndNotify(forModes:)`](readinbackgroundandnotify(formodes_)~b02c33.md) — Reads from the file or communications channel in the background and posts a notification when finished.
- [`readToEndOfFileInBackgroundAndNotify()`](readtoendoffileinbackgroundandnotify().md) — Reads to the end of file from the file or communications channel in the background and posts a notification when finished.
- [`readToEndOfFileInBackgroundAndNotify(forModes:)`](readtoendoffileinbackgroundandnotify(formodes_)~8e695d.md) — Reads to the end of file from the file or communications channel in the background and posts a notification when finished.
- [`waitForDataInBackgroundAndNotify()`](waitfordatainbackgroundandnotify().md) — Asynchronously checks to see if data is available.
- [`waitForDataInBackgroundAndNotify(forModes:)`](waitfordatainbackgroundandnotify(formodes_)~0cd980.md) — Asynchronously checks to see if data is available.
