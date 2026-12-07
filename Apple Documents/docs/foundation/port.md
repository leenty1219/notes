---
title: "Port"
path: /documentation/foundation/port
url: https://developer.apple.com/documentation/foundation/port
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Port

*Class*

An abstract class that represents a communication channel.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class Port
```

## Overview

Communication occurs between [`Port`](port.md) objects, which typically reside in different threads or tasks. The distributed objects system uses [`Port`](port.md) objects to send [`PortMessage`](portmessage.md) objects back and forth. Implement interapplication communication using distributed objects whenever possible and use [`Port`](port.md) objects only when necessary.

To receive incoming messages, add [`Port`](port.md) objects to an instance of [`RunLoop`](runloop.md) as input sources. [`NSConnection`](nsconnection.md) objects automatically add their receive port when initialized.

When the [`Port`](port.md) object receives a port message, it forwards the message to its delegate in a [`handleMachMessage(_:)`](nsmachportdelegate/handlemachmessage(__)~bbd615.md) or [`handle(_:)`](portdelegate/handle(__)~87a948.md) message. The delegate should implement only one of these methods to process the incoming message in whatever form desired. [`handleMachMessage(_:)`](nsmachportdelegate/handlemachmessage(__)~bbd615.md) provides a message as a raw Mach message beginning with a `msg_header_t` structure. [`handle(_:)`](portdelegate/handle(__)~87a948.md) provides a message as an instance of [`PortMessage`](portmessage.md), which is an object-oriented wrapper for a Mach message. If a delegate has not been set, the `NSPort` object handles the message itself.

When you are finished using a port object, you must explicitly invalidate the port object prior to sending it a `release` message. Similarly, if your application uses garbage collection, you must invalidate the port object before removing any strong references to it. If you do not invalidate the port, the resulting port object may linger and create a memory leak. To invalidate the port object, invoke its [`invalidate()`](port/invalidate().md) method.

Foundation defines three concrete subclasses of `NSPort`. [`NSMachPort`](nsmachport.md) and [`MessagePort`](messageport.md) allow local (on the same machine) communication only. [`SocketPort`](socketport.md) allows for both local and remote communication, but may be more expensive than the others for the local case. When creating an `NSPort` object, using [allocWithZone:](nsport-allocwithzone.md) or [`port`](nsport/port.md), an [`NSMachPort`](nsmachport.md) object is created instead.

For backward compatibility on Mach, `-[NSPort allocWithZone:]` returns an instance of the [`NSMachPort`](nsmachport.md) class when sent to this class. Otherwise, it returns an instance of a concrete subclass that can be used for messaging between threads or processes on the local machine, or, in the case of [`SocketPort`](socketport.md), between processes on separate machines.

> **Important**
>
>  [`Port`](port.md) conforms to the [`NSCoding`](nscoding.md) protocol, but only supports coding by an [`NSPortCoder`](nsportcoder.md). [`Port`](port.md) and its subclasses do not support archiving.

## Topics

### Validation

- [`invalidate()`](port/invalidate().md) — Marks the receiver as invalid and posts an [`didBecomeInvalidNotification`](port/didbecomeinvalidnotification.md) to the default notification center.
- [`isValid`](port/isvalid.md) — A Boolean value that indicates whether the receiver is valid.

### Working with the delegate

- [`setDelegate(_:)`](port/setdelegate(__)~de57f8.md) — Sets the receiver’s delegate to a given object.
- [`delegate()`](port/delegate().md) — Returns the receiver’s delegate.

### Setting information

- [`send(before:components:from:reserved:)`](port/send(before_components_from_reserved_)~1215d4.md) — This method is provided for subclasses that have custom types of `NSPort`.
- [`send(before:msgid:components:from:reserved:)`](port/send(before_msgid_components_from_reserved_)~9da77a.md) — This method is provided for subclasses that have custom types of `NSPort`.
- [`reservedSpaceLength`](port/reservedspacelength.md) — The number of bytes of space reserved by the receiver for sending data.

### Port monitoring

- [`remove(from:forMode:)`](port/remove(from_formode_)~0223a3.md) — This method should be implemented by a subclass to stop monitoring of a port when removed from a give run loop in a given input mode.
- [`schedule(in:forMode:)`](port/schedule(in_formode_)~49b145.md) — This method should be implemented by a subclass to set up monitoring of a port when added to a given run loop in a given input mode.

### Working with notifications

- [`didBecomeInvalidNotification`](port/didbecomeinvalidnotification.md) — Posted from the [`invalidate()`](port/invalidate().md) method, which is invoked when the `NSPort` is deallocated or when it notices that its communication channel has been damaged. The notification object is the `NSPort` object that has ...

### Working with notification messages

- [`Port.DidBecomeInvalidMessage`](port/didbecomeinvalidmessage.md) — A message the system sends when a port becomes invalid.

### Data Types

- [`SocketNativeHandle`](socketnativehandle.md) — Type for the platform-specific native socket handle.

### Initializers

- [`init(coder:)`](port/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`MessagePort`](messageport.md) — A port that can be used as an endpoint for distributed object connections (or raw messaging).
- [`NSMachPort`](nsmachport.md) — A port that can be used as an endpoint for distributed object connections (or raw messaging).
- [`SocketPort`](socketport.md) — A port that represents a BSD socket.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Sockets

- [`Host`](host.md) — A representation of an individual host on the network. *(deprecated)*
- [`SocketPort`](socketport.md) — A port that represents a BSD socket.
