---
title: "IPv6Address.Scope"
path: /documentation/network/ipv6address/scope
url: https://developer.apple.com/documentation/network/ipv6address/scope
kind: enum
module: Network
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# IPv6Address.Scope

*Enumeration*

An IPv6 multicast scope.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
enum Scope
```

## Topics

### Scope Values

- [`IPv6Address.Scope.nodeLocal`](scope/nodelocal.md) — The node-local multicast scope.
- [`IPv6Address.Scope.linkLocal`](scope/linklocal.md) — The link-local multicast scope.
- [`IPv6Address.Scope.siteLocal`](scope/sitelocal.md) — The site-local multicast scope.
- [`IPv6Address.Scope.organizationLocal`](scope/organizationlocal.md) — The organization-local multicast scope.
- [`IPv6Address.Scope.global`](scope/global.md) — The global multicast scope.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.

## See Also

### Inspecting Address Properties

- [`rawValue`](rawvalue.md) — The raw data of an IPv6 address.
- [`interface`](interface.md) — The IPv6 scoped interface associated with this address.
- [`multicastScope`](multicastscope.md) — The IPv6 multicast scope of the address.
- [`isAny`](isany.md) — A Boolean indicating whether the address is the unspecified address (::).
- [`is6to4`](is6to4.md) — A Boolean indicating whether the address is a 6to4 address.
- [`isIPv4Compatabile`](isipv4compatabile.md) — A Boolean indicating whether the address is IPv4-compatible.
- [`isIPv4Mapped`](isipv4mapped.md) — A Boolean indicating whether the address is an IPv4-mapped address.
- [`isLinkLocal`](islinklocal.md) — A Boolean indicating whether this address is in a link-local range.
- [`isLoopback`](isloopback.md) — A Boolean indicating whether this address is a loopback address for the local device.
- [`isMulticast`](ismulticast.md) — A Boolean indicating whether this address is a multicast address.
