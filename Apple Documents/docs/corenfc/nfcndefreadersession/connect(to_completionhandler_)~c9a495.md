---
title: "connect(to:completionHandler:)"
path: /documentation/corenfc/nfcndefreadersession/connect(to:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfcndefreadersession/connect(to:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# connect(to:completionHandler:)

*Instance Method*

Connects the reader session to a tag and activates that tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func connect(to tag: any NFCNDEFTag, completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func connect(to tag: any NFCNDEFTag) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Parameters

- `tag`: A tag that the reader session should attempt connecting to.
- `completionHandler`: A handler that the reader session invokes after completing the tag-connect request. The handler has the following parameter:

  - **error**: `nil` when the session successfully connects to the tag; otherwise, an [`NSError`](../../foundation/nserror.md) object.

  The session calls `completionHandler` on the dispatch queue provided when creating the [`NFCNDEFReaderSession`](../nfcndefreadersession.md).

## Discussion

A tag stays connected until your app connects to a different tag or restarts polling. Connecting to a tag that is already connected has no effect.
