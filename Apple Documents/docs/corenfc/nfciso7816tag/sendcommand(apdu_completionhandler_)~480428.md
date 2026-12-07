---
title: "sendCommand(apdu:completionHandler:)"
path: /documentation/corenfc/nfciso7816tag/sendcommand(apdu:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso7816tag/sendcommand(apdu:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# sendCommand(apdu:completionHandler:)

*Instance Method*

Sends an application protocol data unit (APDU) to the tag and receives a response APDU.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func sendCommand(apdu: NFCISO7816APDU, completionHandler: @escaping @Sendable (Data, UInt8, UInt8, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func sendCommand(apdu: NFCISO7816APDU) async throws -> (Data, UInt8, UInt8)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Parameters

- `apdu`: An application protocol data unit to send to the tag.
- `completionHandler`: A handler that the reader session invokes after the operation completes. The handler has the following parameters:

  - **responseData**: The response data, which may be empty even if the operation completes successfully.
- **sw1**: The SW1 command-processing status byte. This value is always valid.
- **sw2**: The SW2 command-processing status byte. This value is always valid.
- **error**: `nil` when the operation completes successfully; otherwise, an [`NSError`](../../foundation/nserror.md) object when there’s a communication issue with the tag.

## Discussion

When you send a `SELECT` command with a [`p1Parameter`](../nfciso7816apdu/p1parameter.md) value of `0x04`, your app must support one of the applications listed in the [`ISO7816 application identifiers for NFC Tag Reader Session`](../../bundleresources/entitlements/com.apple.developer.nfc.readersession.iso7816.select-identifiers.md) property list key. Otherwise, the `completionHandler` receives an [`NFCReaderError.Code.readerErrorSecurityViolation`](../nfcreadererror-swift.struct/code/readererrorsecurityviolation.md) error.

The session calls `completionHandler` on the dispatch queue that you provided when creating the [`NFCTagReaderSession`](../nfctagreadersession.md) object.

## Default Implementations

### NFCISO7816Tag Implementations

- [`sendCommand(apdu:)`](sendcommand(apdu_)~c7d3b1.md)

## See Also

### Sending a Command

- [`sendCommand(apdu:resultHandler:)`](sendcommand(apdu_resulthandler_)~6b5c17.md) — Sends an application protocol data unit (APDU) to the tag and receives a response APDU.
- [`NFCISO7816APDU`](../nfciso7816apdu.md) — An object representing an ISO 7816 application protocol data unit (APDU).
- [`NFCISO7816ResponseAPDU`](../nfciso7816responseapdu.md) — An object containing the response from the tag.
