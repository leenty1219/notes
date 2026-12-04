---
title: "acceptConnectionInBackgroundAndNotify()"
path: /documentation/foundation/filehandle/acceptconnectioninbackgroundandnotify()
url: https://developer.apple.com/documentation/foundation/filehandle/acceptconnectioninbackgroundandnotify()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# acceptConnectionInBackgroundAndNotify()

*Instance Method*

Accepts a socket connection (for stream-type sockets only) in the background and creates a file handle for the “near” (client) end of the communications channel.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func acceptConnectionInBackgroundAndNotify()
```

## Discussion

This method asynchronously creates a file handle for the other end of the socket connection and returns that object by posting a [`NSFileHandleConnectionAccepted`](../nsnotification/name-swift.struct/nsfilehandleconnectionaccepted.md) notification in the current thread. The notification includes a `userInfo` dictionary with the created `NSFileHandle` object, which is accessible using the `NSFileHandleNotificationFileHandleItem` key.

You must call this method from a thread that has an active run loop.

### Special Considerations

The receiver must be created by an [`init(fileDescriptor:)`](init(filedescriptor_)~6ef04c.md) message that takes as an argument a stream-type socket created by the appropriate system routine, *and that is being listened on*. In other words, you must `bind()` the socket, and ensure that the socket has a connection backlog defined by `listen()`.

The object that will write data to the returned file handle must add itself as an observer of [`NSFileHandleConnectionAccepted`](../nsnotification/name-swift.struct/nsfilehandleconnectionaccepted.md).

Note that this method does not continue to listen for connection requests after it posts [`NSFileHandleConnectionAccepted`](../nsnotification/name-swift.struct/nsfilehandleconnectionaccepted.md). If you want to keep getting notified, you need to call [`acceptConnectionInBackgroundAndNotify()`](acceptconnectioninbackgroundandnotify().md) again in your observer method.

## See Also

### Related Documentation

- [`enqueue(_:postingStyle:coalesceMask:forModes:)`](../notificationqueue/enqueue(__postingstyle_coalescemask_formodes_)~88b4c6.md) — Adds a notification to the notification queue with a specified posting style, criteria for coalescing, and run loop mode.

### Reading asynchronously with notifications

- [`acceptConnectionInBackgroundAndNotify(forModes:)`](acceptconnectioninbackgroundandnotify(formodes_)~6d7888.md) — Accepts a socket connection (for stream-type sockets only) in the background and creates a file handle for the “near” (client) end of the communications channel.
- [`readInBackgroundAndNotify()`](readinbackgroundandnotify().md) — Reads from the file or communications channel in the background and posts a notification when finished.
- [`readInBackgroundAndNotify(forModes:)`](readinbackgroundandnotify(formodes_)~b02c33.md) — Reads from the file or communications channel in the background and posts a notification when finished.
- [`readToEndOfFileInBackgroundAndNotify()`](readtoendoffileinbackgroundandnotify().md) — Reads to the end of file from the file or communications channel in the background and posts a notification when finished.
- [`readToEndOfFileInBackgroundAndNotify(forModes:)`](readtoendoffileinbackgroundandnotify(formodes_)~8e695d.md) — Reads to the end of file from the file or communications channel in the background and posts a notification when finished.
- [`waitForDataInBackgroundAndNotify()`](waitfordatainbackgroundandnotify().md) — Asynchronously checks to see if data is available.
- [`waitForDataInBackgroundAndNotify(forModes:)`](waitfordatainbackgroundandnotify(formodes_)~0cd980.md) — Asynchronously checks to see if data is available.
