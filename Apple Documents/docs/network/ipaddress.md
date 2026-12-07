---
title: "IPAddress"
path: /documentation/network/ipaddress
url: https://developer.apple.com/documentation/network/ipaddress
kind: protocol
module: Network
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# IPAddress

*Protocol*

An abstract protocol you use to interact with IP addresses.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
protocol IPAddress : Sendable
```

## Topics

### Creating Addresses

- [`init(_:)`](ipaddress/init(__)~00a2b9.md) — Initializes an IP address with a string.
- [`init(_:_:)`](ipaddress/init(____)~2e71c0.md) — Initializes an IP address with data.

### Inspecting Address Properties

- [`rawValue`](ipaddress/rawvalue.md) — The raw data of an IP address.
- [`interface`](ipaddress/interface.md) — The interface associated with this address, such as the IPv6 scoped interface.
- [`isLinkLocal`](ipaddress/islinklocal.md) — A Boolean indicating whether this address is in a link-local range.
- [`isLoopback`](ipaddress/isloopback.md) — A Boolean indicating whether this address is a loopback address for the local device.
- [`isMulticast`](ipaddress/ismulticast.md) — A Boolean indicating whether this address is a multicast address.

## Relationships

### Inherits From

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`IPv4Address`](ipv4address.md) — A structure containing an IPv4 address.
- [`IPv6Address`](ipv6address.md) — A structure containing an IPv6 address.

## See Also

### Internet Addresses

- [`IPv4Address`](ipv4address.md) — A structure containing an IPv4 address.
- [`IPv6Address`](ipv6address.md) — A structure containing an IPv6 address.
