---
title: "sendMiFareISO7816Command(_:completionHandler:)"
path: /documentation/corenfc/nfcmifaretag/sendmifareiso7816command(_:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfcmifaretag/sendmifareiso7816command(_:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# sendMiFareISO7816Command(_:completionHandler:)

*Instance Method*

Sends an ISO 7816 command APDU to the tag and receives a response APDU.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func sendMiFareISO7816Command(_ apdu: NFCISO7816APDU, completionHandler: @escaping @Sendable (Data, UInt8, UInt8, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func sendMiFareISO7816Command(_ apdu: NFCISO7816APDU) async throws -> (Data, UInt8, UInt8)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Parameters

- `apdu`: An ISO 7816-4 command APDU object.
- `completionHandler`: A handler that the reader session invokes after the operation completes. The session calls `completionHandler` on the dispatch queue that you provided when creating the [`NFCTagReaderSession`](../nfctagreadersession.md) object.

  The handler has the following parameters:

  - **responseData**: An [`NSData`](../../foundation/nsdata.md) object containing the APDU response.
- **sw1**: The SW1 command-processing status byte.
- **sw2**: The SW2 command-processing status byte.
- **error**: `nil` when the operation is successful; otherwise, an [`NSError`](../../foundation/nserror.md) object indicating that a problem occurred while communicating with the tag, or that the tag doesn’t support ISO 7816-4 commands.

## Discussion

Use this method to send commands to tags that have a [`mifareFamily`](mifarefamily.md) value of either [`NFCMiFareFamily.plus`](../nfcmifarefamily/plus.md) or [`NFCMiFareFamily.desfire`](../nfcmifarefamily/desfire.md).

## Default Implementations

### NFCMiFareTag Implementations

- [`sendMiFareISO7816Command(_:)`](sendmifareiso7816command(__)~5967f3.md)

## See Also

### Sending Commands

- [`sendMiFareCommand(commandPacket:completionHandler:)`](sendmifarecommand(commandpacket_completionhandler_)~61a165.md) — Sends a native MIFARE command to the tag.
