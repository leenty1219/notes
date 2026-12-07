---
title: "queryNDEFStatus(completionHandler:)"
path: /documentation/corenfc/nfcndeftag/queryndefstatus(completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfcndeftag/queryndefstatus(completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# queryNDEFStatus(completionHandler:)

*Instance Method*

Asks the reader session for the NDEF support status of the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func queryNDEFStatus(completionHandler: @escaping @Sendable (NFCNDEFStatus, Int, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func queryNDEFStatus() async throws -> (NFCNDEFStatus, Int)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Parameters

- `completionHandler`: The handler invoked by the reader session that provides the NDEF support status. The handler has the following parameters:

  - **status**: The [`NFCNDEFStatus`](../nfcndefstatus.md) of the tag.
- **capacity**: Indicates the maximum NDEF message size, in bytes, that you can store on the tag.
- **error**: An [`NSError`](../../foundation/nserror.md) object if the query fails; otherwise, `nil`.

  The session calls `completionHandler` on the dispatch queue provided when creating the [`NFCNDEFReaderSession`](../nfcndefreadersession.md).

## See Also

### Getting the Tag Status

- [`isAvailable`](isavailable.md) — A Boolean value that determines whether the NDEF tag is available in the current reader session.
- [`NFCNDEFStatus`](../nfcndefstatus.md) — Constants that indicate status for an NDEF tag.
