---
title: "includesPeerToPeer"
path: /documentation/foundation/netservice/includespeertopeer
url: https://developer.apple.com/documentation/foundation/netservice/includespeertopeer
kind: property
module: Foundation
platforms: "iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.10+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# includesPeerToPeer

*Instance Property*

Specifies whether to also publish, resolve, or monitor this service over peer-to-peer Bluetooth and Wi-Fi, if available.

**Availability:** iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.10+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
var includesPeerToPeer: Bool { get set }
```

## Discussion

This property must be set before calling [`publish()`](publish().md) or [`publish(options:)`](publish(options_)~d21358.md), [`resolve(withTimeout:)`](resolve(withtimeout_)~c2a3ac.md)`, or [`startMonitoring()`](startmonitoring().md) in order to take effect.

## See Also

### Configuring Network Services

- [`data(fromTXTRecord:)`](data(fromtxtrecord_)~b9ade0.md) — Returns an `NSData` object representing a TXT record formed from a given dictionary. *(deprecated)*
- [`dictionary(fromTXTRecord:)`](dictionary(fromtxtrecord_)~0b59c7.md) — Returns a dictionary representing a TXT record given as an `NSData` object. *(deprecated)*
- [`addresses`](addresses.md) — A read-only array containing `NSData` objects, each of which contains a socket address for the service. *(deprecated)*
- [`domain`](domain.md) — A string containing the domain for this service. *(deprecated)*
- [`getInputStream(_:outputStream:)`](getinputstream(__outputstream_)~d1fc6e.md) — Creates a pair of input and output streams for the receiver and returns a Boolean value that indicates whether they were retrieved successfully. *(deprecated)*
- [`name`](name.md) — A string containing the name of this service. *(deprecated)*
- [`type`](type.md) — The type of the published service. *(deprecated)*
- [`txtRecordData()`](txtrecorddata().md) — Returns the TXT record for the receiver. *(deprecated)*
- [`setTXTRecord(_:)`](settxtrecord(__)~001ea4.md) — Sets the TXT record for the receiver, and returns a Boolean value that indicates whether the operation was successful. *(deprecated)*
- [`delegate`](delegate.md) — The delegate for the receiver. *(deprecated)*
