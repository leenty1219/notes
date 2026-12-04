---
title: "writeWithoutEncryption(serviceCodeList:blockList:blockData:completionHandler:)"
path: /documentation/corenfc/nfcfelicatag/writewithoutencryption(servicecodelist:blocklist:blockdata:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfcfelicatag/writewithoutencryption(servicecodelist:blocklist:blockdata:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# writeWithoutEncryption(serviceCodeList:blockList:blockData:completionHandler:)

*Instance Method*

Sends the Write Without Encryption command, as defined by the FeliCa card specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func writeWithoutEncryption(serviceCodeList: [Data], blockList: [Data], blockData: [Data], completionHandler: @escaping @Sendable (Int, Int, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func writeWithoutEncryption(serviceCodeList: [Data], blockList: [Data], blockData: [Data]) async throws -> (Int, Int)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## See Also

### Reading and Writing Without Encryption

- [`readWithoutEncryption(serviceCodeList:blockList:completionHandler:)`](readwithoutencryption(servicecodelist_blocklist_completionhandler_)~113475.md) — Sends the Read Without Encryption command, as defined by the FeliCa card specification, to the tag.
