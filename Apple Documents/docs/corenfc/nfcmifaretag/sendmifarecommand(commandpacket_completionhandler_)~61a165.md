---
title: "sendMiFareCommand(commandPacket:completionHandler:)"
path: /documentation/corenfc/nfcmifaretag/sendmifarecommand(commandpacket:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfcmifaretag/sendmifarecommand(commandpacket:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# sendMiFareCommand(commandPacket:completionHandler:)

*Instance Method*

Sends a native MIFARE command to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func sendMiFareCommand(commandPacket command: Data, completionHandler: @escaping @Sendable (Data, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func sendMiFareCommand(commandPacket command: Data) async throws -> Data
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Parameters

- `command`: A MIFARE command. For [`NFCMiFareFamily.ultralight`](../nfcmifarefamily/ultralight.md) commands, you must calculate a 2-byte CRC value and append it to the end of the `command` data.
- `completionHandler`: A handler that the reader session invokes after the operation completes. The session calls `completionHandler` on the dispatch queue that you provided when creating the [`NFCTagReaderSession`](../nfctagreadersession.md) object.

  The handler has the following parameters:

  - **response**: An [`NSData`](../../foundation/nsdata.md) object containing the tag’s response data for the command.
- **error**: `nil` when the operation is successful; otherwise, an [`NSError`](../../foundation/nserror.md) object indicating that a problem occurred while communicating with the tag.

## Discussion

Use this method to send commands to tags that are from the [`NFCMiFareFamily.ultralight`](../nfcmifarefamily/ultralight.md), [`NFCMiFareFamily.plus`](../nfcmifarefamily/plus.md), and [`NFCMiFareFamily.desfire`](../nfcmifarefamily/desfire.md) product families.

This method supports command chaining, passing the full response composed of the individual fragments to the `completionHandler`.

> **Note**
>
>  This method doesn’t support the Crypto1 protocol.

## See Also

### Sending Commands

- [`sendMiFareISO7816Command(_:completionHandler:)`](sendmifareiso7816command(__completionhandler_)~8ae2e2.md) — Sends an ISO 7816 command APDU to the tag and receives a response APDU.
