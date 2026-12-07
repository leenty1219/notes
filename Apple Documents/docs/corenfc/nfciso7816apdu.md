---
title: "NFCISO7816APDU"
path: /documentation/corenfc/nfciso7816apdu
url: https://developer.apple.com/documentation/corenfc/nfciso7816apdu
kind: class
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# NFCISO7816APDU

*Class*

An object representing an ISO 7816 application protocol data unit (APDU).

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
class NFCISO7816APDU
```

## Topics

### Creating an APDU Object

- [`init(instructionClass:instructionCode:p1Parameter:p2Parameter:data:expectedResponseLength:)`](nfciso7816apdu/init(instructionclass_instructioncode_p1parameter_p2parameter_data_expectedresponselength_)~60f2d4.md) — Creates an APDU object with the instruction class and code, parameter bytes, and expected response length.
- [`init(data:)`](nfciso7816apdu/init(data_)~bd64cf.md) — Creates an APDU object with the data buffer containing the full APDU.

### Getting the Instruction Bytes

- [`instructionClass`](nfciso7816apdu/instructionclass.md) — The value of the instruction class (CLA) byte.
- [`instructionCode`](nfciso7816apdu/instructioncode.md) — The value of the instruction code (INS) byte.

### Get the Parameter Bytes

- [`p1Parameter`](nfciso7816apdu/p1parameter.md) — The value of the P1 parameter byte.
- [`p2Parameter`](nfciso7816apdu/p2parameter.md) — The value of the P2 parameter byte.

### Getting the APDU Data

- [`data`](nfciso7816apdu/data.md) — The data to transmit.

### Getting the Expected Response Length

- [`expectedResponseLength`](nfciso7816apdu/expectedresponselength.md) — The expected response data length (Le) in bytes.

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

### Sending a Command

- [`sendCommand(apdu:resultHandler:)`](nfciso7816tag/sendcommand(apdu_resulthandler_)~6b5c17.md) — Sends an application protocol data unit (APDU) to the tag and receives a response APDU.
- [`sendCommand(apdu:completionHandler:)`](nfciso7816tag/sendcommand(apdu_completionhandler_)~480428.md) — Sends an application protocol data unit (APDU) to the tag and receives a response APDU.
- [`NFCISO7816ResponseAPDU`](nfciso7816responseapdu.md) — An object containing the response from the tag.
