---
title: "requestService(nodeCodeList:completionHandler:)"
path: /documentation/corenfc/nfcfelicatag/requestservice(nodecodelist:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfcfelicatag/requestservice(nodecodelist:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# requestService(nodeCodeList:completionHandler:)

*Instance Method*

Sends the Request Service command, as defined by the FeliCa card specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func requestService(nodeCodeList: [Data], completionHandler: @escaping @Sendable ([Data], (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func requestService(nodeCodeList: [Data]) async throws -> [Data]
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## See Also

### Requesting Services

- [`requestServiceV2(nodeCodeList:completionHandler:)`](requestservicev2(nodecodelist_completionhandler_)~401946.md) — Sends the Request Service V2 command, as defined by the FeliCa card specification, to the tag.
- [`EncryptionId`](../encryptionid.md) — Encryption identifiers indicating the type of encryption algorithm used in the response of a Request Service V2 command. *(deprecated)*
