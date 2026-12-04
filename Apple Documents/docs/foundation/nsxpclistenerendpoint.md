---
title: "NSXPCListenerEndpoint"
path: /documentation/foundation/nsxpclistenerendpoint
url: https://developer.apple.com/documentation/foundation/nsxpclistenerendpoint
kind: class
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSXPCListenerEndpoint

*Class*

An object that names a specific XPC listener.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSXPCListenerEndpoint
```

## Overview

An instance of [`NSXPCListenerEndpoint`](nsxpclistenerendpoint.md) may be retrieved from an [`NSXPCListener`](nsxpclistener.md) instance and sent over existing [`NSXPCConnection`](nsxpcconnection.md)s. A process may then use the endpoint to create a new [`NSXPCConnection`](nsxpcconnection.md) to the original [`NSXPCListener`](nsxpclistener.md).

This pattern is useful if you have a service which multiplexes work to other services. The service can act as an intermediate helper. The requesting application does not need to know specifically which service it is connecting to, just that it implements a known [`NSXPCInterface`](nsxpcinterface.md).

## Topics

### Initializers

- [`init(coder:)`](nsxpclistenerendpoint/init(coder_)~4dd5ba.md)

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

### XPC Services

- [`NSXPCListener`](nsxpclistener.md) — A listener that waits for new incoming connections, configures them, and accepts or rejects them.
- [`NSXPCListenerDelegate`](nsxpclistenerdelegate.md) — The protocol that delegates to the XPC listener use to accept or reject new connections.
