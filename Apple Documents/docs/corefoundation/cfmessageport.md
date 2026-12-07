---
title: "CFMessagePort"
path: /documentation/corefoundation/cfmessageport
url: https://developer.apple.com/documentation/corefoundation/cfmessageport
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMessagePort

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFMessagePort
```

## Overview

CFMessagePort objects provide a communications channel that can transmit arbitrary data between multiple threads or processes on the local machine.

You create a local message port with [`CFMessagePortCreateLocal(_:_:_:_:_:)`](cfmessageportcreatelocal(__________)~717105.md) and make it available to other processes by giving it a name, either when you create it or later with [`CFMessagePortSetName(_:_:)`](cfmessageportsetname(____)~d96893.md). Other processes then connect to it using [`CFMessagePortCreateRemote(_:_:)`](cfmessageportcreateremote(____)~f4bb14.md), specifying the name of the port.

To listen for messages, you need to create a run loop source with [`CFMessagePortCreateRunLoopSource(_:_:_:)`](cfmessageportcreaterunloopsource(______)~63c251.md) and add it to a run loop with [`CFRunLoopAddSource(_:_:_:)`](cfrunloopaddsource(______)~59c1ff.md).

> **Important**
>
>  If you want to tear down the connection, you must invalidate the port (using [`CFMessagePortInvalidate(_:)`](cfmessageportinvalidate(__)~92e2f8.md)) before releasing the runloop source and the message port object.

Your message port’s callback function will be called when a message arrives. To send data, you store the data in a CFData object and call [`CFMessagePortSendRequest(_:_:_:_:_:_:_:)`](cfmessageportsendrequest(______________)~7dccf4.md). You can optionally have the function wait for a reply and return the reply in another CFData object.

Message ports only support communication on the local machine. For network communication, you have to use a [`CFSocket`](cfsocket.md) object.

## Topics

### Creating a CFMessagePort Object

- [`CFMessagePortCreateLocal(_:_:_:_:_:)`](cfmessageportcreatelocal(__________)~717105.md) — Returns a local CFMessagePort object.
- [`CFMessagePortCreateRemote(_:_:)`](cfmessageportcreateremote(____)~f4bb14.md) — Returns a CFMessagePort object connected to a remote port.

### Configuring a CFMessagePort Object

- [`CFMessagePortCreateRunLoopSource(_:_:_:)`](cfmessageportcreaterunloopsource(______)~63c251.md) — Creates a CFRunLoopSource object for a CFMessagePort object.
- [`CFMessagePortSetInvalidationCallBack(_:_:)`](cfmessageportsetinvalidationcallback(____)~d1aba0.md) — Sets the callback function invoked when a CFMessagePort object is invalidated.
- [`CFMessagePortSetName(_:_:)`](cfmessageportsetname(____)~d96893.md) — Sets the name of a local CFMessagePort object.

### Using a Message Port

- [`CFMessagePortInvalidate(_:)`](cfmessageportinvalidate(__)~92e2f8.md) — Invalidates a CFMessagePort object, stopping it from receiving or sending any more messages.
- [`CFMessagePortSendRequest(_:_:_:_:_:_:_:)`](cfmessageportsendrequest(______________)~7dccf4.md) — Sends a message to a remote CFMessagePort object.
- [`CFMessagePortSetDispatchQueue(_:_:)`](cfmessageportsetdispatchqueue(____)~ae304d.md) — Schedules callbacks for the specified message port on the specified dispatch queue.

### Examining a Message Port

- [`CFMessagePortGetContext(_:_:)`](cfmessageportgetcontext(____)~8182f6.md) — Returns the context information for a CFMessagePort object.
- [`CFMessagePortGetInvalidationCallBack(_:)`](cfmessageportgetinvalidationcallback(__)~acebad.md) — Returns the invalidation callback function for a CFMessagePort object.
- [`CFMessagePortGetName(_:)`](cfmessageportgetname(__)~d538b5.md) — Returns the name with which a CFMessagePort object is registered.
- [`CFMessagePortIsRemote(_:)`](cfmessageportisremote(__)~8c23df.md) — Returns a Boolean value that indicates whether a CFMessagePort object represents a remote port.
- [`CFMessagePortIsValid(_:)`](cfmessageportisvalid(__)~f619f9.md) — Returns a Boolean value that indicates whether a CFMessagePort object is valid and able to send or receive messages.

### Getting the CFMessagePort Type ID

- [`CFMessagePortGetTypeID()`](cfmessageportgettypeid().md) — Returns the type identifier for the CFMessagePort opaque type.

### Callbacks

- [`CFMessagePortCallBack`](cfmessageportcallback.md) — Callback invoked to process a message received on a CFMessagePort object.
- [`CFMessagePortInvalidationCallBack`](cfmessageportinvalidationcallback.md) — Callback invoked when a CFMessagePort object is invalidated.

### Data Types

- [`CFMessagePortContext`](cfmessageportcontext.md) — A structure that contains program-defined data and callbacks with which you can configure a CFMessagePort object’s behavior.

### Constants

- [CFMessagePortSendRequest Error Codes](1561514-cfmessageportsendrequest-error-c.md) — Error codes for `CFMessagePortSendRequest`.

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
