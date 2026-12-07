---
title: "CFMachPort"
path: /documentation/corefoundation/cfmachport
url: https://developer.apple.com/documentation/corefoundation/cfmachport
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMachPort

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFMachPort
```

## Overview

A CFMachPort object is a wrapper for a native Mach port (`mach_port_t`). Mach ports are the native communication channel for the macOS kernel.

CFMachPort does not provide a function to send messages, so you primarily use a CFMachPort object if you need to listen to a Mach port that you obtained by other means. You can get a callback when a message arrives on the port or when the port becomes invalid, such as when the native port dies.

To listen for messages you need to create a run loop source with [`CFMachPortCreateRunLoopSource(_:_:_:)`](cfmachportcreaterunloopsource(______)~449ee3.md) and add it to a run loop with [`CFRunLoopAddSource(_:_:_:)`](cfrunloopaddsource(______)~59c1ff.md).

> **Important**
>
>  If you want to tear down the connection, you must invalidate the port (using [`CFMachPortInvalidate(_:)`](cfmachportinvalidate(__)~29f69d.md)) before releasing the runloop source and the Mach port object.

To send data, you must use the Mach APIs with the native Mach port, which is not described here. Alternatively, you can use a [`CFMessagePort`](cfmessageport.md) object, which can send arbitrary data.

Mach ports only support communication on the local machine. For network communication, you have to use a [`CFSocket`](cfsocket.md) object.

## Topics

### Creating a CFMachPort Object

- [`CFMachPortCreate(_:_:_:_:)`](cfmachportcreate(________)~a4e7ba.md) — Creates a CFMachPort object with a new Mach port.
- [`CFMachPortCreateWithPort(_:_:_:_:_:)`](cfmachportcreatewithport(__________)~64aa66.md) — Creates a CFMachPort object for a pre-existing native Mach port.

### Configuring a CFMachPort Object

- [`CFMachPortInvalidate(_:)`](cfmachportinvalidate(__)~29f69d.md) — Invalidates a CFMachPort object, stopping it from receiving any more messages.
- [`CFMachPortCreateRunLoopSource(_:_:_:)`](cfmachportcreaterunloopsource(______)~449ee3.md) — Creates a CFRunLoopSource object for a CFMachPort object.
- [`CFMachPortSetInvalidationCallBack(_:_:)`](cfmachportsetinvalidationcallback(____)~d40062.md) — Sets the callback function invoked when a CFMachPort object is invalidated.

### Examining a CFMachPort Object

- [`CFMachPortGetContext(_:_:)`](cfmachportgetcontext(____)~632e39.md) — Returns the context information for a CFMachPort object.
- [`CFMachPortGetInvalidationCallBack(_:)`](cfmachportgetinvalidationcallback(__)~713d8f.md) — Returns the invalidation callback function for a CFMachPort object.
- [`CFMachPortGetPort(_:)`](cfmachportgetport(__)~8783e6.md) — Returns the native Mach port represented by a CFMachPort object.
- [`CFMachPortIsValid(_:)`](cfmachportisvalid(__)~c4f508.md) — Returns a Boolean value that indicates whether a CFMachPort object is valid and able to receive messages.

### Getting the CFMachPort Type ID

- [`CFMachPortGetTypeID()`](cfmachportgettypeid().md) — Returns the type identifier for the CFMachPort opaque type.

### Callbacks

- [`CFMachPortCallBack`](cfmachportcallback.md) — Callback invoked to process a message received on a CFMachPort object.
- [`CFMachPortInvalidationCallBack`](cfmachportinvalidationcallback.md) — Callback invoked when a CFMachPort object is invalidated.

### Data Types

- [`CFMachPortContext`](cfmachportcontext.md) — A structure that contains program-defined data and callbacks with which you can configure a CFMachPort object’s behavior.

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
