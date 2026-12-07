---
title: "CFReadStream"
path: /documentation/corefoundation/cfreadstream
url: https://developer.apple.com/documentation/corefoundation/cfreadstream
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFReadStream

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFReadStream
```

## Overview

`CFReadStream` provides an interface for reading a byte stream either synchronously or asynchronously. You can create streams that read bytes from a block of memory, a file, or a generic socket. All streams need to be opened, using [`CFReadStreamOpen(_:)`](cfreadstreamopen(__)~157122.md), before reading.

Use [`CFWriteStream`](cfwritestream.md) for writing byte streams. The CFNetwork framework defines an additional type of stream for reading responses to HTTP requests.

CFReadStream is “toll-free bridged” with its Cocoa Foundation counterpart, [`InputStream`](../foundation/inputstream.md). This means that the Core Foundation type is interchangeable in function or method calls with the bridged Foundation object. Therefore, in a method where you see an `NSInputStream *` parameter, you can pass in a CFReadStreamRef, and in a function where you see a CFReadStreamRef parameter, you can pass in an `NSInputStream` instance. Note, however, that you may have either a delegate or callbacks but not both. See [Toll-Free Bridged Types](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFDesignConcepts/Articles/tollFreeBridgedTypes.html#//apple_ref/doc/uid/TP40010677) for more information on toll-free bridging.

## Topics

### Creating a Read Stream

- [`CFReadStreamCreateWithBytesNoCopy(_:_:_:_:)`](cfreadstreamcreatewithbytesnocopy(________)~39be3e.md) — Creates a readable stream for a block of memory.
- [`CFReadStreamCreateWithFile(_:_:)`](cfreadstreamcreatewithfile(____)~503c5e.md) — Creates a readable stream for a file.

### Opening and Closing a Read Stream

- [`CFReadStreamClose(_:)`](cfreadstreamclose(__)~6bc902.md) — Closes a readable stream.
- [`CFReadStreamOpen(_:)`](cfreadstreamopen(__)~157122.md) — Opens a stream for reading.

### Reading from a Stream

- [`CFReadStreamRead(_:_:_:)`](cfreadstreamread(______)~cfcc89.md) — Reads data from a readable stream.

### Scheduling a Read Stream

- [`CFReadStreamScheduleWithRunLoop(_:_:_:)`](cfreadstreamschedulewithrunloop(______)~cb3b74.md) — Schedules a stream into a run loop.
- [`CFReadStreamUnscheduleFromRunLoop(_:_:_:)`](cfreadstreamunschedulefromrunloop(______)~a3aca0.md) — Removes a read stream from a given run loop.

### Examining Stream Properties

- [`CFReadStreamCopyProperty(_:_:)`](cfreadstreamcopyproperty(____)~1bc479.md) — Returns the value of a property for a stream.
- [`CFReadStreamGetBuffer(_:_:_:)`](cfreadstreamgetbuffer(______)~e3544d.md) — Returns a pointer to a stream’s internal buffer of unread data, if possible.
- [`CFReadStreamCopyError(_:)`](cfreadstreamcopyerror(__)~c9fc1b.md) — Returns the error associated with a stream.
- [`CFReadStreamGetError(_:)`](cfreadstreamgeterror(__)~f1abd4.md) — Returns the error status of a stream. *(deprecated)*
- [`CFReadStreamGetStatus(_:)`](cfreadstreamgetstatus(__)~8f5411.md) — Returns the current state of a stream.
- [`CFReadStreamHasBytesAvailable(_:)`](cfreadstreamhasbytesavailable(__)~fc4aef.md) — Returns a Boolean value that indicates whether a readable stream has data that can be read without blocking.

### Setting Stream Properties

- [`CFReadStreamSetClient(_:_:_:_:)`](cfreadstreamsetclient(________)~2bbc00.md) — Assigns a client to a stream, which receives callbacks when certain events occur.
- [`CFReadStreamSetProperty(_:_:_:)`](cfreadstreamsetproperty(______)~eb1035.md) — Sets the value of a property for a stream.

### Getting the CFReadStream Type ID

- [`CFReadStreamGetTypeID()`](cfreadstreamgettypeid().md) — Returns the type identifier the `CFReadStream` opaque type.

### Callbacks

- [`CFReadStreamClientCallBack`](cfreadstreamclientcallback.md) — Callback invoked when certain types of activity takes place on a readable stream.

### Data Types

- [`CFStreamClientContext`](cfstreamclientcontext.md) — A structure that contains program-defined data and callbacks with which you can configure a stream’s client behavior.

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
