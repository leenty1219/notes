---
title: "requestServiceV2(nodeCodeList:completionHandler:)"
path: /documentation/corenfc/nfcfelicatag/requestservicev2(nodecodelist:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfcfelicatag/requestservicev2(nodecodelist:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# requestServiceV2(nodeCodeList:completionHandler:)

*Instance Method*

Sends the Request Service V2 command, as defined by the FeliCa card specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func requestServiceV2(nodeCodeList: [Data], completionHandler: @escaping @Sendable (Int, Int, NFCFeliCaEncryptionId, [Data], [Data], (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func requestServiceV2(nodeCodeList: [Data]) async throws -> (Int, Int, NFCFeliCaEncryptionId, [Data], [Data])
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## See Also

### Requesting Services

- [`requestService(nodeCodeList:completionHandler:)`](requestservice(nodecodelist_completionhandler_)~3115f2.md) — Sends the Request Service command, as defined by the FeliCa card specification, to the tag.
- [`EncryptionId`](../encryptionid.md) — Encryption identifiers indicating the type of encryption algorithm used in the response of a Request Service V2 command. *(deprecated)*
