---
title: "readWithoutEncryption(serviceCodeList:blockList:completionHandler:)"
path: /documentation/corenfc/nfcfelicatag/readwithoutencryption(servicecodelist:blocklist:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfcfelicatag/readwithoutencryption(servicecodelist:blocklist:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# readWithoutEncryption(serviceCodeList:blockList:completionHandler:)

*Instance Method*

Sends the Read Without Encryption command, as defined by the FeliCa card specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func readWithoutEncryption(serviceCodeList: [Data], blockList: [Data], completionHandler: @escaping @Sendable (Int, Int, [Data], (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func readWithoutEncryption(serviceCodeList: [Data], blockList: [Data]) async throws -> (Int, Int, [Data])
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## See Also

### Reading and Writing Without Encryption

- [`writeWithoutEncryption(serviceCodeList:blockList:blockData:completionHandler:)`](writewithoutencryption(servicecodelist_blocklist_blockdata_completionhandler_)~7d1961.md) — Sends the Write Without Encryption command, as defined by the FeliCa card specification, to the tag.
