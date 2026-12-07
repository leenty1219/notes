---
title: "dictionary(fromTXTRecord:)"
path: /documentation/foundation/netservice/dictionary(fromtxtrecord:)
url: https://developer.apple.com/documentation/foundation/netservice/dictionary(fromtxtrecord:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# dictionary(fromTXTRecord:)

*Type Method*

Returns a dictionary representing a TXT record given as an `NSData` object.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
class func dictionary(fromTXTRecord txtData: Data) -> [String : Data]
```

## Parameters

- `txtData`: A data object encoding a TXT record.

## Return Value

A dictionary representing `txtData`. The dictionary’s keys are `NSString` objects using UTF8 encoding. The values associated with all the dictionary’s keys are `NSData` objects that encapsulate strings or data. Fails an assertion if `txtData` cannot be represented as an `NSDictionary` object.

## See Also

### Configuring Network Services

- [`data(fromTXTRecord:)`](data(fromtxtrecord_)~b9ade0.md) — Returns an `NSData` object representing a TXT record formed from a given dictionary. *(deprecated)*
- [`addresses`](addresses.md) — A read-only array containing `NSData` objects, each of which contains a socket address for the service. *(deprecated)*
- [`domain`](domain.md) — A string containing the domain for this service. *(deprecated)*
- [`includesPeerToPeer`](includespeertopeer.md) — Specifies whether to also publish, resolve, or monitor this service over peer-to-peer Bluetooth and Wi-Fi, if available. *(deprecated)*
- [`getInputStream(_:outputStream:)`](getinputstream(__outputstream_)~d1fc6e.md) — Creates a pair of input and output streams for the receiver and returns a Boolean value that indicates whether they were retrieved successfully. *(deprecated)*
- [`name`](name.md) — A string containing the name of this service. *(deprecated)*
- [`type`](type.md) — The type of the published service. *(deprecated)*
- [`txtRecordData()`](txtrecorddata().md) — Returns the TXT record for the receiver. *(deprecated)*
- [`setTXTRecord(_:)`](settxtrecord(__)~001ea4.md) — Sets the TXT record for the receiver, and returns a Boolean value that indicates whether the operation was successful. *(deprecated)*
- [`delegate`](delegate.md) — The delegate for the receiver. *(deprecated)*
