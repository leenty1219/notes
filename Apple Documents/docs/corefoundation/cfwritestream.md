---
title: "CFWriteStream"
path: /documentation/corefoundation/cfwritestream
url: https://developer.apple.com/documentation/corefoundation/cfwritestream
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFWriteStream

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFWriteStream
```

## Overview

`CFWriteStream` provides an interface for writing a byte stream either synchronously or asynchronously. You can create streams that write bytes to a block of memory, a file, or a generic socket. All streams need to be opened, using [`CFWriteStreamOpen(_:)`](cfwritestreamopen(__)~60b07e.md), before writing.

Use [`CFReadStream`](cfreadstream.md) for reading byte streams, and for the functions, such as [`CFStreamCreatePairWithSocketToHost(_:_:_:_:_:)`](cfstreamcreatepairwithsockettohost(__________)~7d4151.md), that create socket streams).

`CFWriteStream` is “toll-free bridged” with its Cocoa Foundation counterpart, [`OutputStream`](../foundation/outputstream.md). This means that the Core Foundation type is interchangeable in function or method calls with the bridged Foundation object. Therefore, in a method where you see an `NSOutputStream *` parameter, you can pass in a `CFWriteStreamRef`, and in a function where you see a `CFWriteStreamRef` parameter, you can pass in an `NSOutputStream` instance. Note, however, that you may have either a delegate or callbacks but not both. See [Toll-Free Bridged Types](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFDesignConcepts/Articles/tollFreeBridgedTypes.html#//apple_ref/doc/uid/TP40010677) for more information on toll-free bridging.

## Topics

### Creating a Write Stream

- [`CFWriteStreamCreateWithAllocatedBuffers(_:_:)`](cfwritestreamcreatewithallocatedbuffers(____)~63ab2a.md) — Creates a writable stream for a growable block of memory.
- [`CFWriteStreamCreateWithBuffer(_:_:_:)`](cfwritestreamcreatewithbuffer(______)~919bca.md) — Creates a writable stream for a fixed-size block of memory.
- [`CFWriteStreamCreateWithFile(_:_:)`](cfwritestreamcreatewithfile(____)~fbd425.md) — Creates a writable stream for a file.

### Opening and Closing a Stream

- [`CFWriteStreamClose(_:)`](cfwritestreamclose(__)~41b3a8.md) — Closes a writable stream.
- [`CFWriteStreamOpen(_:)`](cfwritestreamopen(__)~60b07e.md) — Opens a stream for writing.

### Writing to a Stream

- [`CFWriteStreamWrite(_:_:_:)`](cfwritestreamwrite(______)~7b7cc3.md) — Writes data to a writable stream.

### Scheduling a Write Stream

- [`CFWriteStreamScheduleWithRunLoop(_:_:_:)`](cfwritestreamschedulewithrunloop(______)~b820fe.md) — Schedules a stream into a run loop.
- [`CFWriteStreamUnscheduleFromRunLoop(_:_:_:)`](cfwritestreamunschedulefromrunloop(______)~5efd72.md) — Removes a stream from a particular run loop.

### Examining Stream Properties

- [`CFWriteStreamCanAcceptBytes(_:)`](cfwritestreamcanacceptbytes(__)~0561ed.md) — Returns whether a writable stream can accept new data without blocking.
- [`CFWriteStreamCopyProperty(_:_:)`](cfwritestreamcopyproperty(____)~6f234c.md) — Returns the value of a property for a stream.
- [`CFWriteStreamCopyError(_:)`](cfwritestreamcopyerror(__)~386a29.md) — Returns the error associated with a stream.
- [`CFWriteStreamGetError(_:)`](cfwritestreamgeterror(__)~baf42d.md) — Returns the error status of a stream. *(deprecated)*
- [`CFWriteStreamGetStatus(_:)`](cfwritestreamgetstatus(__)~2b45e4.md) — Returns the current state of a stream.

### Setting Stream Properties

- [`CFWriteStreamSetClient(_:_:_:_:)`](cfwritestreamsetclient(________)~8dff37.md) — Assigns a client to a stream, which receives callbacks when certain events occur.
- [`CFWriteStreamSetProperty(_:_:_:)`](cfwritestreamsetproperty(______)~23feb8.md) — Sets the value of a property for a stream.

### Getting the CFWriteStream Type ID

- [`CFWriteStreamGetTypeID()`](cfwritestreamgettypeid().md) — Returns the type identifier of all CFWriteStream objects.

### Callbacks

- [`CFWriteStreamClientCallBack`](cfwritestreamclientcallback.md) — Callback invoked when certain types of activity takes place on a writable stream.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Opaque Types

- [`CFAllocator`](cfallocator.md)
- [`CFArray`](cfarray.md)
- [`CFAttributedString`](cfattributedstring.md)
- [`CFBag`](cfbag.md)
- [`CFBinaryHeap`](cfbinaryheap.md)
- [`CFBitVector`](cfbitvector.md)
- [`CFBoolean`](cfboolean.md)
- [`CFBundle`](cfbundle.md)
- [`CFCalendar`](cfcalendar.md)
- [`CFCharacterSet`](cfcharacterset.md)
- [`CFData`](cfdata.md)
- [`CFDate`](cfdate.md)
- [`CFDateFormatter`](cfdateformatter.md)
- [`CFDictionary`](cfdictionary.md)
- [`CFError`](cferror.md)
