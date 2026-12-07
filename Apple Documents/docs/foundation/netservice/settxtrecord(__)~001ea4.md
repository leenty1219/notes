---
title: "setTXTRecord(_:)"
path: /documentation/foundation/netservice/settxtrecord(_:)
url: https://developer.apple.com/documentation/foundation/netservice/settxtrecord(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# setTXTRecord(_:)

*Instance Method*

Sets the TXT record for the receiver, and returns a Boolean value that indicates whether the operation was successful.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
func setTXTRecord(_ recordData: Data?) -> Bool
```

## Parameters

- `recordData`: The TXT record for the receiver.

## Return Value

[`true`](../../swift/true.md) if `recordData` is successfully set as the TXT record, otherwise [`false`](../../swift/false.md).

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
- [`delegate`](delegate.md) — The delegate for the receiver. *(deprecated)*
