---
title: "makeReadSource(fileDescriptor:queue:)"
path: /documentation/dispatch/dispatchsource/makereadsource(filedescriptor:queue:)
url: https://developer.apple.com/documentation/dispatch/dispatchsource/makereadsource(filedescriptor:queue:)
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# makeReadSource(fileDescriptor:queue:)

*Type Method*

Creates a new dispatch source object for reading bytes from the specified file.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class func makeReadSource(fileDescriptor: Int32, queue: DispatchQueue? = nil) -> any DispatchSourceRead
```

## Parameters

- `fileDescriptor`: A file descriptor pointing to an open file or socket. The dispatch source begins reading at the file descriptor’s current location.
- `queue`: The dispatch queue to which to execute the installed handlers.

## Return Value

A dispatch source object that conforms to the [`DispatchSourceRead`](../dispatchsourceread.md) protocol.

## Discussion

After creating the dispatch source, use the methods of the [`DispatchSourceProtocol`](../dispatchsourceprotocol.md) protocol to install the event handlers you need. The returned dispatch source is in the inactive state initially. When you are ready to begin processing events, call its [`activate()`](../dispatchobject/activate().md) method.

As the system reads the contents of the file or socket, it calls your event handler to process the bytes.

## See Also

### Creating a File System Source

- [`makeWriteSource(fileDescriptor:queue:)`](makewritesource(filedescriptor_queue_)~6186b1.md) — Creates a new dispatch source object for writing data to the specified file.
- [`makeFileSystemObjectSource(fileDescriptor:eventMask:queue:)`](makefilesystemobjectsource(filedescriptor_eventmask_queue_)~2555ce.md) — Creates a new dispatch source object for monitoring file-system events.
- [`DispatchSourceRead`](../dispatchsourceread.md) — A dispatch source object for reading data from a file descriptor.
- [`DispatchSourceWrite`](../dispatchsourcewrite.md) — A dispatch source object for writing data to a file descriptor.
- [`DispatchSourceFileSystemObject`](../dispatchsourcefilesystemobject.md) — A dispatch source that monitors events associated with a file descriptor.
- [`DispatchSource.FileSystemEvent`](filesystemevent.md) — Events involving a change to a file system object.
