---
title: "waitForDataInBackgroundAndNotify(forModes:)"
path: /documentation/foundation/filehandle/waitfordatainbackgroundandnotify(formodes:)
url: https://developer.apple.com/documentation/foundation/filehandle/waitfordatainbackgroundandnotify(formodes:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# waitForDataInBackgroundAndNotify(forModes:)

*Instance Method*

Asynchronously checks to see if data is available.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func waitForDataInBackgroundAndNotify(forModes modes: [RunLoop.Mode]?)
```

## Parameters

- `modes`: The runloop modes in which the data available notification can be posted.

## Discussion

When the data becomes available, this method posts a [`NSFileHandleDataAvailable`](../nsnotification/name-swift.struct/nsfilehandledataavailable.md) notification on the current thread. This method differs from [`waitForDataInBackgroundAndNotify()`](waitfordatainbackgroundandnotify().md) in that `modes` specifies the run-loop mode (or modes) in which [`NSFileHandleDataAvailable`](../nsnotification/name-swift.struct/nsfilehandledataavailable.md) can be posted.

You must call this method from a thread that has an active run loop.

## See Also

### Reading asynchronously with notifications

- [`acceptConnectionInBackgroundAndNotify()`](acceptconnectioninbackgroundandnotify().md) — Accepts a socket connection (for stream-type sockets only) in the background and creates a file handle for the “near” (client) end of the communications channel.
- [`acceptConnectionInBackgroundAndNotify(forModes:)`](acceptconnectioninbackgroundandnotify(formodes_)~6d7888.md) — Accepts a socket connection (for stream-type sockets only) in the background and creates a file handle for the “near” (client) end of the communications channel.
- [`readInBackgroundAndNotify()`](readinbackgroundandnotify().md) — Reads from the file or communications channel in the background and posts a notification when finished.
- [`readInBackgroundAndNotify(forModes:)`](readinbackgroundandnotify(formodes_)~b02c33.md) — Reads from the file or communications channel in the background and posts a notification when finished.
- [`readToEndOfFileInBackgroundAndNotify()`](readtoendoffileinbackgroundandnotify().md) — Reads to the end of file from the file or communications channel in the background and posts a notification when finished.
- [`readToEndOfFileInBackgroundAndNotify(forModes:)`](readtoendoffileinbackgroundandnotify(formodes_)~8e695d.md) — Reads to the end of file from the file or communications channel in the background and posts a notification when finished.
- [`waitForDataInBackgroundAndNotify()`](waitfordatainbackgroundandnotify().md) — Asynchronously checks to see if data is available.
