---
title: "DispatchSourceRead"
path: /documentation/dispatch/dispatchsourceread
url: https://developer.apple.com/documentation/dispatch/dispatchsourceread
kind: protocol
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchSourceRead

*Protocol*

A dispatch source object for reading data from a file descriptor.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
protocol DispatchSourceRead : DispatchSourceProtocol, Sendable
```

## Overview

You do not adopt this protocol in your objects. Instead, use the [`makeReadSource(fileDescriptor:queue:)`](dispatchsource/makereadsource(filedescriptor_queue_)~9cb235.md) method to create an object that adopts this protocol.

## Relationships

### Inherits From

- [`DispatchSourceProtocol`](dispatchsourceprotocol.md) — Defines a common set of properties and methods that are shared with all dispatch source types.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`DispatchSource`](dispatchsource.md) — An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.

## See Also

### Creating a File System Source

- [`makeReadSource(fileDescriptor:queue:)`](dispatchsource/makereadsource(filedescriptor_queue_)~9cb235.md) — Creates a new dispatch source object for reading bytes from the specified file.
- [`makeWriteSource(fileDescriptor:queue:)`](dispatchsource/makewritesource(filedescriptor_queue_)~6186b1.md) — Creates a new dispatch source object for writing data to the specified file.
- [`makeFileSystemObjectSource(fileDescriptor:eventMask:queue:)`](dispatchsource/makefilesystemobjectsource(filedescriptor_eventmask_queue_)~2555ce.md) — Creates a new dispatch source object for monitoring file-system events.
- [`DispatchSourceWrite`](dispatchsourcewrite.md) — A dispatch source object for writing data to a file descriptor.
- [`DispatchSourceFileSystemObject`](dispatchsourcefilesystemobject.md) — A dispatch source that monitors events associated with a file descriptor.
- [`DispatchSource.FileSystemEvent`](dispatchsource/filesystemevent.md) — Events involving a change to a file system object.
