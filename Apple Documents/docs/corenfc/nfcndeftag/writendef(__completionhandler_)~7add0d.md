---
title: "writeNDEF(_:completionHandler:)"
path: /documentation/corenfc/nfcndeftag/writendef(_:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfcndeftag/writendef(_:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# writeNDEF(_:completionHandler:)

*Instance Method*

Saves an NDEF message to a writable tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func writeNDEF(_ ndefMessage: NFCNDEFMessage, completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func writeNDEF(_ ndefMessage: NFCNDEFMessage) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Parameters

- `ndefMessage`: The NDEF message to write to the tag.
- `completionHandler`: The handler invoked by the reader session after completing the write request. The session calls `completionHandler` on the dispatch queue provided when creating the [`NFCNDEFReaderSession`](../nfcndefreadersession.md).

  The handler has the following parameter:

  - **error**: An [`NSError`](../../foundation/nserror.md) object if the write request fails. A value of `nil` indicates that the write was successful.

## Discussion

To determine whether the tag is writable, call [`queryNDEFStatus(completionHandler:)`](queryndefstatus(completionhandler_)~9341b0.md) and check that the `status` is [`NFCNDEFStatus.readWrite`](../nfcndefstatus/readwrite.md).

## See Also

### Writing to the Tag

- [`writeLock(completionHandler:)`](writelock(completionhandler_)~035a5a.md) — Changes the NDEF tag status to read-only, preventing future write operations.
