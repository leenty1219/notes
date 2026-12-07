---
title: "getInputStream(_:outputStream:)"
path: /documentation/foundation/netservice/getinputstream(_:outputstream:)
url: https://developer.apple.com/documentation/foundation/netservice/getinputstream(_:outputstream:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# getInputStream(_:outputStream:)

*Instance Method*

Creates a pair of input and output streams for the receiver and returns a Boolean value that indicates whether they were retrieved successfully.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
func getInputStream(_ inputStream: UnsafeMutablePointer<InputStream?>?, outputStream: UnsafeMutablePointer<OutputStream?>?) -> Bool
```

## Parameters

- `inputStream`: Upon return, the input stream for the receiver. Pass `NULL` if you do not need this stream.
- `outputStream`: Upon return, the output stream for the receiver. Pass `NULL` if you do not need this stream.

## Return Value

[`true`](../../swift/true.md) if the streams are created successfully, otherwise [`false`](../../swift/false.md).

## Discussion

After this method is called, no delegate callbacks are called by the receiver.

> **Note**
>
>  If automatic reference counting is not used, the input and output streams returned through the parameters are *retained*, which means that you are responsible for releasing them to avoid memory leaks.

## See Also

### Configuring Network Services

- [`data(fromTXTRecord:)`](data(fromtxtrecord_)~b9ade0.md) — Returns an `NSData` object representing a TXT record formed from a given dictionary. *(deprecated)*
- [`dictionary(fromTXTRecord:)`](dictionary(fromtxtrecord_)~0b59c7.md) — Returns a dictionary representing a TXT record given as an `NSData` object. *(deprecated)*
- [`addresses`](addresses.md) — A read-only array containing `NSData` objects, each of which contains a socket address for the service. *(deprecated)*
- [`domain`](domain.md) — A string containing the domain for this service. *(deprecated)*
- [`includesPeerToPeer`](includespeertopeer.md) — Specifies whether to also publish, resolve, or monitor this service over peer-to-peer Bluetooth and Wi-Fi, if available. *(deprecated)*
- [`name`](name.md) — A string containing the name of this service. *(deprecated)*
- [`type`](type.md) — The type of the published service. *(deprecated)*
- [`txtRecordData()`](txtrecorddata().md) — Returns the TXT record for the receiver. *(deprecated)*
- [`setTXTRecord(_:)`](settxtrecord(__)~001ea4.md) — Sets the TXT record for the receiver, and returns a Boolean value that indicates whether the operation was successful. *(deprecated)*
- [`delegate`](delegate.md) — The delegate for the receiver. *(deprecated)*
