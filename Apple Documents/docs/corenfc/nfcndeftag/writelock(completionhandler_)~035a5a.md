---
title: "writeLock(completionHandler:)"
path: /documentation/corenfc/nfcndeftag/writelock(completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfcndeftag/writelock(completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# writeLock(completionHandler:)

*Instance Method*

Changes the NDEF tag status to read-only, preventing future write operations.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func writeLock(completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func writeLock() async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Parameters

- `completionHandler`: The handler invoked by the reader session after completing the lock request. The session calls `completionHandler` on the dispatch queue provided when creating the [`NFCNDEFReaderSession`](../nfcndefreadersession.md).

  The handler has the following parameter:

  - **error**: An [`NSError`](../../foundation/nserror.md) object if the write request fails. A value of `nil` indicates that the session locked the tag and future write requests aren’t possible.

## Discussion

Calling this method updates the write access condition byte in the NDEF File Control of the tag’s file system, thus locking the tag. This is a permanent action that you cannot undo. After locking the tag, you can no longer write data to it.

## See Also

### Writing to the Tag

- [`writeNDEF(_:completionHandler:)`](writendef(__completionhandler_)~7add0d.md) — Saves an NDEF message to a writable tag.
