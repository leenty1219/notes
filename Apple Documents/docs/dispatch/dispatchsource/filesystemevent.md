---
title: "DispatchSource.FileSystemEvent"
path: /documentation/dispatch/dispatchsource/filesystemevent
url: https://developer.apple.com/documentation/dispatch/dispatchsource/filesystemevent
kind: struct
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchSource.FileSystemEvent

*Structure*

Events involving a change to a file system object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct FileSystemEvent
```

## Topics

### File System Event Flags

- [`all`](filesystemevent/all.md) — All changes related to the file system object.
- [`attrib`](filesystemevent/attrib.md) — Changes to the metadata of the file system object.
- [`delete`](filesystemevent/delete.md) — The deletion of the file system object.
- [`extend`](filesystemevent/extend.md) — Changes to the size of the file system object.
- [`funlock`](filesystemevent/funlock.md) — The unlocking of the file system object.
- [`link`](filesystemevent/link.md) — Changes to the link count of the file system object.
- [`rename`](filesystemevent/rename.md) — Changes to the name of the file system object.
- [`revoke`](filesystemevent/revoke.md) — The revocation of the file system object.
- [`write`](filesystemevent/write.md) — The writing of data to the file system object.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Creating a File System Source

- [`makeReadSource(fileDescriptor:queue:)`](makereadsource(filedescriptor_queue_)~9cb235.md) — Creates a new dispatch source object for reading bytes from the specified file.
- [`makeWriteSource(fileDescriptor:queue:)`](makewritesource(filedescriptor_queue_)~6186b1.md) — Creates a new dispatch source object for writing data to the specified file.
- [`makeFileSystemObjectSource(fileDescriptor:eventMask:queue:)`](makefilesystemobjectsource(filedescriptor_eventmask_queue_)~2555ce.md) — Creates a new dispatch source object for monitoring file-system events.
- [`DispatchSourceRead`](../dispatchsourceread.md) — A dispatch source object for reading data from a file descriptor.
- [`DispatchSourceWrite`](../dispatchsourcewrite.md) — A dispatch source object for writing data to a file descriptor.
- [`DispatchSourceFileSystemObject`](../dispatchsourcefilesystemobject.md) — A dispatch source that monitors events associated with a file descriptor.
