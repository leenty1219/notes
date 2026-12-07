---
title: "contentKeySession(_:didProvide:forInitializationData:)"
path: /documentation/avfoundation/avcontentkeysessiondelegate/contentkeysession(_:didprovide:forinitializationdata:)
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysessiondelegate/contentkeysession(_:didprovide:forinitializationdata:)
kind: method
module: AVFoundation
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# contentKeySession(_:didProvide:forInitializationData:)

*Instance Method*

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```swift
optional func contentKeySession(_ session: AVContentKeySession, didProvide keyRequests: [AVContentKeyRequest], forInitializationData initializationData: Data?)
```

## See Also

### Updating and retrying content key requests

- [`contentKeySession(_:externalProtectionStatusDidChangeFor:)`](contentkeysession(__externalprotectionstatusdidchangefor_)~27e83f.md) — Tells the delegate when external protection state has changed.
- [`contentKeySession(_:didUpdatePersistableContentKey:forContentKeyIdentifier:)`](contentkeysession(__didupdatepersistablecontentkey_forcontentkeyidentifier_)~fbe825.md) — Provides the receiver with an updated persistable content key for a specific key request.
- [`contentKeySession(_:shouldRetry:reason:)`](contentkeysession(__shouldretry_reason_)~861d24.md) — Provides the receiver with a content key request object to retry.
- [`AVContentKeyRequest.RetryReason`](../avcontentkeyrequest/retryreason.md) — The reason for asking the client to retry a content key request.
- [`contentKeySessionContentProtectionSessionIdentifierDidChange(_:)`](contentkeysessioncontentprotectionsessionidentifierdidchange(__)~6605f7.md) — Tells the receiver the content protection session identifier changed.
- [`contentKeySession(_:contentKeyRequest:didFailWithError:)`](contentkeysession(__contentkeyrequest_didfailwitherror_)~d51351.md) — Tells the receiver that the content key request failed.
- [`contentKeySession(_:contentKeyRequestDidSucceed:)`](contentkeysession(__contentkeyrequestdidsucceed_)~beab5d.md) — Tells the content key session that the response to a content key requeset was successfully processed.
- [`contentKeySessionDidGenerateExpiredSessionReport(_:)`](contentkeysessiondidgenerateexpiredsessionreport(__)~8a4b9f.md) — Notifies the sender that an expired session report has been generated.
