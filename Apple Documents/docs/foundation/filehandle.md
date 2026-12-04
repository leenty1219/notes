---
title: "FileHandle"
path: /documentation/foundation/filehandle
url: https://developer.apple.com/documentation/foundation/filehandle
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# FileHandle

*Class*

An object-oriented wrapper for a file descriptor.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class FileHandle
```

## Mentioned in

- [About Apple File System](about-apple-file-system.md)

## Overview

You use file handle objects to access data associated with files, sockets, pipes, and devices. For files, you can read, write, and seek within the file. For sockets, pipes, and devices, you can use a file handle object to monitor the device and process data asynchronously.

Most creation methods for [`FileHandle`](filehandle.md) cause the file handle object to take ownership of the associated file descriptor. This means that the file handle object both creates the file descriptor and is responsible for closing it later, usually when the system deallocates the file handle object. If you want to use a file handle object with a file descriptor that you created, use the [`init(fileDescriptor:)`](filehandle/init(filedescriptor_)~6ef04c.md) method or use the [`init(fileDescriptor:closeOnDealloc:)`](filehandle/init(filedescriptor_closeondealloc_)~36246e.md) method and pass [`false`](../swift/false.md) for the `flag` parameter.

### Run Loop Considerations

When using a file handle object to communicate asynchronously with a socket, you must initiate the corresponding operations from a thread with an active run loop. Although the read, accept, and wait operations themselves are performed asynchronously on background threads, the file handle uses a run loop source to monitor the operations and notify your code appropriately. Therefore, you must call those methods from your application’s main thread or from any thread where you’ve configured a run loop and are using it to process events.

## Topics

### Creating a file handle

- [`init(fileDescriptor:)`](filehandle/init(filedescriptor_)~6ef04c.md) — Creates and returns a file handle object associated with the specified file descriptor.
- [`init(fileDescriptor:closeOnDealloc:)`](filehandle/init(filedescriptor_closeondealloc_)~36246e.md) — Creates and returns a file handle object associated with the specified file descriptor and deallocation policy.
- [`init(forReadingAtPath:)`](filehandle/init(forreadingatpath_)~7a118a.md) — Returns a file handle initialized for reading the file, device, or named socket at the specified path.
- [`init(forReadingFromURL:)`](filehandle/init(forreadingfromurl_)~1d1ee7.md) — Returns a file handle initialized for reading the file, device, or named socket at the specified URL.
- [`init(forWritingAtPath:)`](filehandle/init(forwritingatpath_)~c78fa1.md) — Returns a file handle initialized for writing to the file, device, or named socket at the specified path.
- [`init(forWritingToURL:)`](filehandle/init(forwritingtourl_)~990a7c.md) — Returns a file handle initialized for writing to the file, device, or named socket at the specified URL.
- [`init(forUpdatingAtPath:)`](filehandle/init(forupdatingatpath_)~2eae56.md) — Returns a file handle initialized for reading and writing to the file, device, or named socket at the specified path.
- [`init(forUpdatingURL:)`](filehandle/init(forupdatingurl_)~8c62d5.md) — Returns a file handle initialized for reading and writing to the file, device, or named socket at the specified URL.
- [`init(coder:)`](filehandle/init(coder_)~4dd5ba.md) — Returns a file handle initialized from data in an unarchiver.

### Getting a file handle

- [`standardError`](filehandle/standarderror.md) — The file handle associated with the standard error file.
- [`standardInput`](filehandle/standardinput.md) — The file handle associated with the standard input file.
- [`standardOutput`](filehandle/standardoutput.md) — The file handle associated with the standard output file.
- [`nullDevice`](filehandle/nulldevice.md) — The file handle associated with a null device.

### Getting a file descriptor

- [`fileDescriptor`](filehandle/filedescriptor.md) — The POSIX file descriptor associated with the receiver.

### Reading from a file handle asynchronously

- [`bytes`](filehandle/bytes.md) — The file’s contents, as an asynchronous sequence of bytes.
- [`FileHandle.AsyncBytes`](filehandle/asyncbytes.md) — An asynchronous sequence of bytes.

### Reading from a file handle synchronously

- [`availableData`](filehandle/availabledata.md) — The data currently available in the receiver.
- [`readToEnd()`](filehandle/readtoend().md) — Reads the available data synchronously up to the end of file or maximum number of bytes.
- [`read(upToCount:)`](filehandle/read(uptocount_)~b9a8eb.md) — Reads data synchronously up to the specified number of bytes.

### Reading asynchronously with notifications

- [`acceptConnectionInBackgroundAndNotify()`](filehandle/acceptconnectioninbackgroundandnotify().md) — Accepts a socket connection (for stream-type sockets only) in the background and creates a file handle for the “near” (client) end of the communications channel.
- [`acceptConnectionInBackgroundAndNotify(forModes:)`](filehandle/acceptconnectioninbackgroundandnotify(formodes_)~6d7888.md) — Accepts a socket connection (for stream-type sockets only) in the background and creates a file handle for the “near” (client) end of the communications channel.
- [`readInBackgroundAndNotify()`](filehandle/readinbackgroundandnotify().md) — Reads from the file or communications channel in the background and posts a notification when finished.
- [`readInBackgroundAndNotify(forModes:)`](filehandle/readinbackgroundandnotify(formodes_)~b02c33.md) — Reads from the file or communications channel in the background and posts a notification when finished.
- [`readToEndOfFileInBackgroundAndNotify()`](filehandle/readtoendoffileinbackgroundandnotify().md) — Reads to the end of file from the file or communications channel in the background and posts a notification when finished.
- [`readToEndOfFileInBackgroundAndNotify(forModes:)`](filehandle/readtoendoffileinbackgroundandnotify(formodes_)~8e695d.md) — Reads to the end of file from the file or communications channel in the background and posts a notification when finished.
- [`waitForDataInBackgroundAndNotify()`](filehandle/waitfordatainbackgroundandnotify().md) — Asynchronously checks to see if data is available.
- [`waitForDataInBackgroundAndNotify(forModes:)`](filehandle/waitfordatainbackgroundandnotify(formodes_)~0cd980.md) — Asynchronously checks to see if data is available.

### Writing to a file handle

- [`write(contentsOf:)`](filehandle/write(contentsof_)~a55da0.md) — Writes the specified data synchronously to the file handle.

### Seeking within a file

- [`offset()`](filehandle/offset().md) — Gets the position of the file pointer within the file.
- [`seekToEnd()`](filehandle/seektoend().md) — Places the file pointer at the end of the file referenced by the file handle and returns the new file offset.
- [`seek(toOffset:)`](filehandle/seek(tooffset_)~b2d1ec.md) — Moves the file pointer to the specified offset within the file.

### Operating on a file

- [`close()`](filehandle/close().md) — Disallows further access to the represented file or communications channel and signals end of file on communications channels that permit writing.
- [`synchronize()`](filehandle/synchronize().md) — Causes all in-memory data and attributes of the file represented by the file handle to write to permanent storage.
- [`truncate(atOffset:)`](filehandle/truncate(atoffset_)~25cc8a.md) — Truncates or extends the file represented by the file handle to a specified offset within the file and puts the file pointer at that position.

### Monitoring for readability and writability

- [`readabilityHandler`](filehandle/readabilityhandler.md) — The block to use for reading the contents of the file handle asynchronously.
- [`writeabilityHandler`](filehandle/writeabilityhandler.md) — The block to use for writing the contents of the file handle asynchronously.

### Working with constants

- [Keys for Notification UserInfo Dictionary](keys-for-notification-userinfo-dictionary.md) — Strings that the system uses as keys in a userinfo dictionary during a file handle notification.
- [Exception Names](exception-names.md) — Constant that defines the name of a file operation exception.

### Working with notifications

- [`NSFileHandleConnectionAccepted`](nsnotification/name-swift.struct/nsfilehandleconnectionaccepted.md) — Posted when a file handle object establishes a socket connection between two processes, creates a file handle object for one end of the connection, and makes this object available to observers.
- [`NSFileHandleDataAvailable`](nsnotification/name-swift.struct/nsfilehandledataavailable.md) — Posted when the file handle determines that data is currently available for reading in a file or at a communications channel.
- [`readCompletionNotification`](filehandle/readcompletionnotification.md) — Posted when the file handle reads the data currently available in a file or at a communications channel.
- [`NSFileHandleReadToEndOfFileCompletion`](nsnotification/name-swift.struct/nsfilehandlereadtoendoffilecompletion.md) — Posted when the file handle reads all data in the file or, in a communications channel, until the other process signals the end of data.

### Working with notification messages

- [`FileHandle.ConnectionAcceptedMessage`](filehandle/connectionacceptedmessage.md) — A message a file handle sends when it creates a socket connection between two processes and creates a file handle for one end of the connection.
- [`FileHandle.DataAvailableMessage`](filehandle/dataavailablemessage.md) — A message a file handle sends when it determines data is available for reading from a file or communications channel.
- [`FileHandle.ReadCompletionMessage`](filehandle/readcompletionmessage.md) — A message a file handle sends when it reads the data currently available in a file or a communication channel.
- [`FileHandle.ReadToEndOfFileCompletionMessage`](filehandle/readtoendoffilecompletionmessage.md) — A message a file handle sends when it reads all data in a file, or another process in a communication channel signals the end of the data.

### Deprecated

- [`readDataToEndOfFile()`](filehandle/readdatatoendoffile().md) — Reads the available data synchronously up to the end of file or maximum number of bytes. *(deprecated)*
- [`readData(ofLength:)`](filehandle/readdata(oflength_)~e9dd52.md) — Reads data synchronously up to the specified number of bytes. *(deprecated)*
- [`write(_:)`](filehandle/write(__)~8a0b06.md) — Writes the specified data synchronously to the file handle. *(deprecated)*
- [`offsetInFile`](filehandle/offsetinfile.md) — The position of the file pointer within the file represented by the file handle. *(deprecated)*
- [`seekToEndOfFile()`](filehandle/seektoendoffile().md) — Places the file pointer at the end of the file referenced by the file handle and returns the new file offset. *(deprecated)*
- [`seek(toFileOffset:)`](filehandle/seek(tofileoffset_)~fab8e9.md) — Moves the file pointer to the specified offset within the file represented by the receiver. *(deprecated)*
- [`closeFile()`](filehandle/closefile().md) — Disallows further access to the represented file or communications channel and signals end of file on communications channels that permit writing. *(deprecated)*
- [`synchronizeFile()`](filehandle/synchronizefile().md) — Causes all in-memory data and attributes of the file represented by the handle to write to permanent storage. *(deprecated)*
- [`truncateFile(atOffset:)`](filehandle/truncatefile(atoffset_)~60467f.md) — Truncates or extends the file represented by the file handle to a specified offset within the file and puts the file pointer at that position. *(deprecated)*
- [`NSFileHandleNotificationMonitorModes`](nsfilehandlenotificationmonitormodes.md) — Currently unused. *(deprecated)*

### Initializers

- [`init(forReadingFrom:)`](filehandle/init(forreadingfrom_)~5d234e.md) — Returns a file handle initialized for reading the file, device, or named socket at the specified URL.
- [`init(forUpdating:)`](filehandle/init(forupdating_)~1fe516.md) — Returns a file handle initialized for reading and writing to the file, device, or named socket at the specified URL.
- [`init(forWritingTo:)`](filehandle/init(forwritingto_)~b2dcc0.md) — Returns a file handle initialized for writing to the file, device, or named socket at the specified URL.

### Default Implementations

- [FileHandle Implementations](filehandle/filehandle-implementations.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managed file access

- [`NSFileSecurity`](nsfilesecurity.md) — A stub class that encapsulates security information about a file.
- [`NSFileVersion`](nsfileversion.md) — A snapshot of a file at a specific point in time.
- [`FileWrapper`](filewrapper.md) — A representation of a node (a file, directory, or symbolic link) in the file system.
