---
title: "NFCVASResponse"
path: /documentation/corenfc/nfcvasresponse
url: https://developer.apple.com/documentation/corenfc/nfcvasresponse
kind: class
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# NFCVASResponse

*Class*

An object representing the response from a single `GET VAS DATA` command.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
class NFCVASResponse
```

## Topics

### Getting the Response Status

- [`status`](nfcvasresponse/status.md) — A response APDU status code.
- [`VASErrorCode`](vaserrorcode.md) — Constants representing APDU status codes for a VAS response. *(deprecated)*

### Getting the VAS Data

- [`vasData`](nfcvasresponse/vasdata.md) — A data object containing the VAS data.

### Getting the Mobile Token

- [`mobileToken`](nfcvasresponse/mobiletoken.md) — A mobile token value.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Receiving VAS Responses

- [`readerSession(_:didReceive:)`](nfcvasreadersessiondelegate/readersession(__didreceive_)~7649f8.md) — Tells the delegate that the reader session received a VAS response.
