---
title: "Host"
path: /documentation/foundation/host
url: https://developer.apple.com/documentation/foundation/host
kind: class
module: Foundation
platforms: "macOS 10.0+ (deprecated 27.2)"
---

# Host

*Class*

A representation of an individual host on the network.

**Availability:** macOS 10.0+ (deprecated 27.2)

```swift
class Host
```

## Overview

The [`Host`](host.md) class provides methods to access the network name and address information for a host. Instances of the [`Host`](host.md) class represent individual *hosts* on a network. Use [`Host`](host.md) objects  to get the current host’s names and addresses and to look up other hosts by name or by address.

To create an [`Host`](host.md) object, use the [`current()`](host/current().md), [`init(address:)`](host/init(address_)~f08c69.md), or [`init(name:)`](host/init(name_)~532708.md) class methods (don’t use `alloc` and `init`). These methods use available network administration services to discover all names and addresses for the host requested. They don’t attempt to contact the host itself, however. This approach avoids untimely delays due to a host being unavailable, but it may result in incomplete information about the host.

An [`Host`](host.md) object contains all of the network addresses and names discovered for a given host by the network administration services. Each [`Host`](host.md) object may contain several addresses and have more than one name. If an [`Host`](host.md) object has more than one name, the additional names are variations on the same name, typically the basic host name plus the fully qualified domain name. For example, with a host name `"sales"` in the domain `"anycorp.com"`, an [`Host`](host.md) object can hold both the names `"sales"` and `"sales.anycorp.com"`.

[`Host`](host.md) methods are thread-safe.

## Topics

### Creating Hosts

- [`current()`](host/current().md) — Returns an `NSHost` object representing the host the process is running on. *(deprecated)*
- [`init(address:)`](host/init(address_)~f08c69.md) — Returns the `NSHost` with the Internet address `address`. *(deprecated)*
- [`init(name:)`](host/init(name_)~532708.md) — Returns a host with a specific name. *(deprecated)*

### Getting Host Information

- [`address`](host/address.md) — Returns one of the network addresses of the receiver. *(deprecated)*
- [`addresses`](host/addresses.md) — Returns all the network addresses of the receiver. *(deprecated)*
- [`name`](host/name.md) — Returns one of the hostnames of the receiver. *(deprecated)*
- [`localizedName`](host/localizedname.md) — Returns the name used as by default when publishing `NSNetServices`. *(deprecated)*
- [`names`](host/names.md) — Returns all the hostnames of the receiver. *(deprecated)*

### Comparing Hosts

- [`isEqual(to:)`](host/isequal(to_)~36f94a.md) — Indicates whether the receiver represents the same host as another `NSHost` object. *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Sockets

- [`Port`](port.md) — An abstract class that represents a communication channel.
- [`SocketPort`](socketport.md) — A port that represents a BSD socket.
