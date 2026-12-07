---
title: "delegate"
path: /documentation/foundation/netservice/delegate
url: https://developer.apple.com/documentation/foundation/netservice/delegate
kind: property
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# delegate

*Instance Property*

The delegate for the receiver.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
unowned(unsafe) var delegate: (any NetServiceDelegate)? { get set }
```

## Discussion

The delegate must conform to the [`NetServiceDelegate`](../netservicedelegate.md) protocol, and is not retained.

> **Backward Compatibility Note**
>
>  This became a property in OS X v10.9 and iOS 7, but the underlying getter and setter methods (`delegate` and `setDelegate`) have been available since this class was first introduced.

## See Also

### Configuring Network Services

- [`data(fromTXTRecord:)`](data(fromtxtrecord_)~b9ade0.md) — Returns an `NSData` object representing a TXT record formed from a given dictionary. *(deprecated)*
- [`dictionary(fromTXTRecord:)`](dictionary(fromtxtrecord_)~0b59c7.md) — Returns a dictionary representing a TXT record given as an `NSData` object. *(deprecated)*
- [`addresses`](addresses.md) — A read-only array containing `NSData` objects, each of which contains a socket address for the service. *(deprecated)*
- [`domain`](domain.md) — A string containing the domain for this service. *(deprecated)*
- [`includesPeerToPeer`](includespeertopeer.md) — Specifies whether to also publish, resolve, or monitor this service over peer-to-peer Bluetooth and Wi-Fi, if available. *(deprecated)*
- [`getInputStream(_:outputStream:)`](getinputstream(__outputstream_)~d1fc6e.md) — Creates a pair of input and output streams for the receiver and returns a Boolean value that indicates whether they were retrieved successfully. *(deprecated)*
- [`name`](name.md) — A string containing the name of this service. *(deprecated)*
- [`type`](type.md) — The type of the published service. *(deprecated)*
- [`txtRecordData()`](txtrecorddata().md) — Returns the TXT record for the receiver. *(deprecated)*
- [`setTXTRecord(_:)`](settxtrecord(__)~001ea4.md) — Sets the TXT record for the receiver, and returns a Boolean value that indicates whether the operation was successful. *(deprecated)*
