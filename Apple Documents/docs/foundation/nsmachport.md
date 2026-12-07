---
title: "NSMachPort"
path: /documentation/foundation/nsmachport
url: https://developer.apple.com/documentation/foundation/nsmachport
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMachPort

*Class*

A port that can be used as an endpoint for distributed object connections (or raw messaging).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSMachPort
```

## Overview

[`NSMachPort`](nsmachport.md) is a subclass of [`Port`](port.md) that wraps a Mach port, the fundamental communication port in macOS. [`NSMachPort`](nsmachport.md) allows for local (on the same machine) communication only. A companion class, [`SocketPort`](socketport.md), allows for both local and remote distributed object communication, but may be more expensive than [`NSMachPort`](nsmachport.md) for the local case.

To use [`NSMachPort`](nsmachport.md) effectively, you should be familiar with Mach ports, port access rights, and Mach messages. See the Mach OS documentation for more information.

> **Note**
>
>  [`NSMachPort`](nsmachport.md) conforms to the [`NSCoding`](nscoding.md) protocol, but only supports coding by an [`NSPortCoder`](nsportcoder.md). [`Port`](port.md) and its subclasses do not support archiving.

## Topics

### Creating and Initializing

- [`port(withMachPort:)`](nsmachport/port(withmachport_)~c03fea.md) — Creates and returns a port object configured with the given Mach port.
- [`port(withMachPort:options:)`](nsmachport/port(withmachport_options_)~08c036.md) — Creates and returns a port object configured with the specified options and the given Mach port.
- [`init(machPort:)`](nsmachport/init(machport_)~fcf085.md) — Initializes a newly allocated `NSMachPort` object with a given Mach port.
- [`init(machPort:options:)`](nsmachport/init(machport_options_)~480c82.md) — Initializes a newly allocated `NSMachPort` object with a given Mach port and the specified options.

### Getting the Mach Port

- [`machPort`](nsmachport/machport.md) — The Mach port used by the receiver, represented as an integer.

### Scheduling the Port on a Run Loop

- [`remove(from:forMode:)`](nsmachport/remove(from_formode_)~0223a3.md) — Removes the receiver from the run loop mode `mode` of `runLoop`.
- [`schedule(in:forMode:)`](nsmachport/schedule(in_formode_)~49b145.md) — Schedules the receiver into the run loop mode `mode` of `runLoop`.

### Getting and Setting the Delegate

- [`delegate()`](nsmachport/delegate().md) — Returns the receiver’s delegate.
- [`setDelegate(_:)`](nsmachport/setdelegate(__)~de57f8.md) — Sets the receiver’s delegate to a given object.

### Constants

- [`NSMachPort.Options`](nsmachport/options.md) — Used to remove access rights to a mach port when the `NSMachPort` object is invalidated or destroyed.

## Relationships

### Inherits From

- [`Port`](port.md) — An abstract class that represents a communication channel.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Legacy

- [`NSMachPortDelegate`](nsmachportdelegate.md) — An interface for handling incoming Mach messages.
- [`MessagePort`](messageport.md) — A port that can be used as an endpoint for distributed object connections (or raw messaging).
- [`PortDelegate`](portdelegate.md) — An interface for handling incoming messages.
- [`PortMessage`](portmessage.md) — A low-level, operating system-independent type for inter-application (and inter-thread) messages.
- [`NSProtocolChecker`](nsprotocolchecker.md) — An object that restricts the messages that can be sent to another object (referred to as the checker’s delegate).
