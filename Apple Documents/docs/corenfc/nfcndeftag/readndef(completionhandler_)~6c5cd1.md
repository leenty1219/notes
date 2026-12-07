---
title: "readNDEF(completionHandler:)"
path: /documentation/corenfc/nfcndeftag/readndef(completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfcndeftag/readndef(completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# readNDEF(completionHandler:)

*Instance Method*

Retrieves an NDEF message from the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func readNDEF(completionHandler: @escaping @Sendable (NFCNDEFMessage?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func readNDEF() async throws -> NFCNDEFMessage
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Parameters

- `completionHandler`: The handler invoked by the reader session that provides the NDEF message. The handler has the following parameters:

  - **message**: An [`NFCNDEFMessage`](../nfcndefmessage.md) object, or `nil` if an error occurs while retrieving the message.
- **error**: An [`NSError`](../../foundation/nserror.md) object if the read request fails; otherwise, `nil`.

  The session calls `completionHandler` on the dispatch queue provided when creating the [`NFCNDEFReaderSession`](../nfcndefreadersession.md).
