---
title: "MessagePort"
path: /documentation/foundation/messageport
url: https://developer.apple.com/documentation/foundation/messageport
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# MessagePort

*Class*

A port that can be used as an endpoint for distributed object connections (or raw messaging).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class MessagePort
```

## Overview

[`MessagePort`](messageport.md) is a subclass of [`Port`](port.md) that allows for local (on the same machine) communication only. A companion class, [`SocketPort`](socketport.md), allows for both local and remote communication, but may be more expensive than [`MessagePort`](messageport.md) for the local case.

[`MessagePort`](messageport.md) defines no additional methods over those already defined by [`Port`](port.md).

> **Note**
>
>  [`MessagePort`](messageport.md) conforms to the [`NSCoding`](nscoding.md) protocol, but only supports coding by an [`NSPortCoder`](nsportcoder.md) object. [`Port`](port.md) and its subclasses do not support archiving.

> **Important**
>
>  Avoid [`MessagePort`](messageport.md). There’s little reason to use [`MessagePort`](messageport.md) rather than [`NSMachPort`](nsmachport.md) or [`SocketPort`](socketport.md). There’s no particular performance or functionality advantage. It is recommended avoiding its use.
>
> [`MessagePort`](messageport.md) may be deprecated in the macOS 10.6 or later.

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

### Related Documentation

- [Distributed Objects Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DistrObjects/DistrObjects.html#//apple_ref/doc/uid/10000102i)

### Legacy

- [`NSMachPortDelegate`](nsmachportdelegate.md) — An interface for handling incoming Mach messages.
- [`NSMachPort`](nsmachport.md) — A port that can be used as an endpoint for distributed object connections (or raw messaging).
- [`PortDelegate`](portdelegate.md) — An interface for handling incoming messages.
- [`PortMessage`](portmessage.md) — A low-level, operating system-independent type for inter-application (and inter-thread) messages.
- [`NSProtocolChecker`](nsprotocolchecker.md) — An object that restricts the messages that can be sent to another object (referred to as the checker’s delegate).
