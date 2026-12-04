---
title: "addresses"
path: /documentation/foundation/netservice/addresses
url: https://developer.apple.com/documentation/foundation/netservice/addresses
kind: property
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# addresses

*Instance Property*

A read-only array containing `NSData` objects, each of which contains a socket address for the service.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
var addresses: [Data]? { get }
```

## Discussion

An array containing `NSData` objects, each of which contains a socket address for the service. Each `NSData` object in the returned array contains an appropriate `sockaddr` structure that you can use to connect to the socket. The exact type of this structure depends on the service to which you are connecting. If no addresses were resolved for the service, the returned array contains zero elements.

It is possible for a single service to resolve to more than one address or not resolve to any addresses. A service might resolve to multiple addresses if the computer publishing the service is currently multihoming.

> **Backward Compatibility Note**
>
>  This became a property in OS X v10.9 and iOS 7, but the underlying getter method (`addresses`) has been available since this class was first introduced.

## See Also

### Related Documentation

- [`resolve()`](resolve().md) — Starts a resolve process for the service. *(deprecated)*

### Configuring Network Services

- [`data(fromTXTRecord:)`](data(fromtxtrecord_)~b9ade0.md) — Returns an `NSData` object representing a TXT record formed from a given dictionary. *(deprecated)*
- [`dictionary(fromTXTRecord:)`](dictionary(fromtxtrecord_)~0b59c7.md) — Returns a dictionary representing a TXT record given as an `NSData` object. *(deprecated)*
- [`domain`](domain.md) — A string containing the domain for this service. *(deprecated)*
- [`includesPeerToPeer`](includespeertopeer.md) — Specifies whether to also publish, resolve, or monitor this service over peer-to-peer Bluetooth and Wi-Fi, if available. *(deprecated)*
- [`getInputStream(_:outputStream:)`](getinputstream(__outputstream_)~d1fc6e.md) — Creates a pair of input and output streams for the receiver and returns a Boolean value that indicates whether they were retrieved successfully. *(deprecated)*
- [`name`](name.md) — A string containing the name of this service. *(deprecated)*
- [`type`](type.md) — The type of the published service. *(deprecated)*
- [`txtRecordData()`](txtrecorddata().md) — Returns the TXT record for the receiver. *(deprecated)*
- [`setTXTRecord(_:)`](settxtrecord(__)~001ea4.md) — Sets the TXT record for the receiver, and returns a Boolean value that indicates whether the operation was successful. *(deprecated)*
- [`delegate`](delegate.md) — The delegate for the receiver. *(deprecated)*
