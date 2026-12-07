---
title: "makeWriteSource(fileDescriptor:queue:)"
path: /documentation/dispatch/dispatchsource/makewritesource(filedescriptor:queue:)
url: https://developer.apple.com/documentation/dispatch/dispatchsource/makewritesource(filedescriptor:queue:)
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# makeWriteSource(fileDescriptor:queue:)

*Type Method*

Creates a new dispatch source object for writing data to the specified file.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class func makeWriteSource(fileDescriptor: Int32, queue: DispatchQueue? = nil) -> any DispatchSourceWrite
```

## Parameters

- `fileDescriptor`: A file descriptor pointing to an open file or socket. The dispatch source begins writing at the file descriptor’s current location.
- `queue`: The dispatch queue to use when executing the installed handlers.

## Return Value

A dispatch source object that conforms to the [`DispatchSourceWrite`](../dispatchsourcewrite.md) protocol.

## Discussion

After creating the dispatch source, use the methods of the [`DispatchSourceProtocol`](../dispatchsourceprotocol.md) protocol to install the event handlers you need. The returned dispatch source is in the inactive state initially. When you are ready to begin processing events, call its [`activate()`](../dispatchobject/activate().md) method.

## See Also

### Creating a File System Source

- [`makeReadSource(fileDescriptor:queue:)`](makereadsource(filedescriptor_queue_)~9cb235.md) — Creates a new dispatch source object for reading bytes from the specified file.
- [`makeFileSystemObjectSource(fileDescriptor:eventMask:queue:)`](makefilesystemobjectsource(filedescriptor_eventmask_queue_)~2555ce.md) — Creates a new dispatch source object for monitoring file-system events.
- [`DispatchSourceRead`](../dispatchsourceread.md) — A dispatch source object for reading data from a file descriptor.
- [`DispatchSourceWrite`](../dispatchsourcewrite.md) — A dispatch source object for writing data to a file descriptor.
- [`DispatchSourceFileSystemObject`](../dispatchsourcefilesystemobject.md) — A dispatch source that monitors events associated with a file descriptor.
- [`DispatchSource.FileSystemEvent`](filesystemevent.md) — Events involving a change to a file system object.
