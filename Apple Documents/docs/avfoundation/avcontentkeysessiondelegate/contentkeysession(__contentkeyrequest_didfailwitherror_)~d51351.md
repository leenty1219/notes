---
title: "contentKeySession(_:contentKeyRequest:didFailWithError:)"
path: /documentation/avfoundation/avcontentkeysessiondelegate/contentkeysession(_:contentkeyrequest:didfailwitherror:)
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysessiondelegate/contentkeysession(_:contentkeyrequest:didfailwitherror:)
kind: method
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# contentKeySession(_:contentKeyRequest:didFailWithError:)

*Instance Method*

Tells the receiver that the content key request failed.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
optional func contentKeySession(_ session: AVContentKeySession, contentKeyRequest keyRequest: AVContentKeyRequest, didFailWithError err: any Error)
```

## Parameters

- `session`: The content key session that initiated the content key request.
- `keyRequest`: The content key request that failed.
- `err`: An instance of [`NSError`](../../foundation/nserror.md) that describes the failure that occurred.

## See Also

### Updating and retrying content key requests

- [`contentKeySession(_:didProvide:forInitializationData:)`](contentkeysession(__didprovide_forinitializationdata_)~040b0a.md)
- [`contentKeySession(_:externalProtectionStatusDidChangeFor:)`](contentkeysession(__externalprotectionstatusdidchangefor_)~27e83f.md) — Tells the delegate when external protection state has changed.
- [`contentKeySession(_:didUpdatePersistableContentKey:forContentKeyIdentifier:)`](contentkeysession(__didupdatepersistablecontentkey_forcontentkeyidentifier_)~fbe825.md) — Provides the receiver with an updated persistable content key for a specific key request.
- [`contentKeySession(_:shouldRetry:reason:)`](contentkeysession(__shouldretry_reason_)~861d24.md) — Provides the receiver with a content key request object to retry.
- [`AVContentKeyRequest.RetryReason`](../avcontentkeyrequest/retryreason.md) — The reason for asking the client to retry a content key request.
- [`contentKeySessionContentProtectionSessionIdentifierDidChange(_:)`](contentkeysessioncontentprotectionsessionidentifierdidchange(__)~6605f7.md) — Tells the receiver the content protection session identifier changed.
- [`contentKeySession(_:contentKeyRequestDidSucceed:)`](contentkeysession(__contentkeyrequestdidsucceed_)~beab5d.md) — Tells the content key session that the response to a content key requeset was successfully processed.
- [`contentKeySessionDidGenerateExpiredSessionReport(_:)`](contentkeysessiondidgenerateexpiredsessionreport(__)~8a4b9f.md) — Notifies the sender that an expired session report has been generated.
