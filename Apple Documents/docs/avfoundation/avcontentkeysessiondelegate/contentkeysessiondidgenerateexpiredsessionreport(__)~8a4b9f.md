---
title: "contentKeySessionDidGenerateExpiredSessionReport(_:)"
path: /documentation/avfoundation/avcontentkeysessiondelegate/contentkeysessiondidgenerateexpiredsessionreport(_:)
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysessiondelegate/contentkeysessiondidgenerateexpiredsessionreport(_:)
kind: method
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 7.0+"
---

# contentKeySessionDidGenerateExpiredSessionReport(_:)

*Instance Method*

Notifies the sender that an expired session report has been generated.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 7.0+

```swift
optional func contentKeySessionDidGenerateExpiredSessionReport(_ session: AVContentKeySession)
```

## Parameters

- `session`: The [`AVContentKeySession`](../avcontentkeysession.md) object that recorded the generation of an expired session report.

## Discussion

This method is invoked when an expired session report is added to the [`storageURL`](../avcontentkeysession/storageurl.md) property.

## See Also

### Updating and retrying content key requests

- [`contentKeySession(_:didProvide:forInitializationData:)`](contentkeysession(__didprovide_forinitializationdata_)~040b0a.md)
- [`contentKeySession(_:externalProtectionStatusDidChangeFor:)`](contentkeysession(__externalprotectionstatusdidchangefor_)~27e83f.md) — Tells the delegate when external protection state has changed.
- [`contentKeySession(_:didUpdatePersistableContentKey:forContentKeyIdentifier:)`](contentkeysession(__didupdatepersistablecontentkey_forcontentkeyidentifier_)~fbe825.md) — Provides the receiver with an updated persistable content key for a specific key request.
- [`contentKeySession(_:shouldRetry:reason:)`](contentkeysession(__shouldretry_reason_)~861d24.md) — Provides the receiver with a content key request object to retry.
- [`AVContentKeyRequest.RetryReason`](../avcontentkeyrequest/retryreason.md) — The reason for asking the client to retry a content key request.
- [`contentKeySessionContentProtectionSessionIdentifierDidChange(_:)`](contentkeysessioncontentprotectionsessionidentifierdidchange(__)~6605f7.md) — Tells the receiver the content protection session identifier changed.
- [`contentKeySession(_:contentKeyRequest:didFailWithError:)`](contentkeysession(__contentkeyrequest_didfailwitherror_)~d51351.md) — Tells the receiver that the content key request failed.
- [`contentKeySession(_:contentKeyRequestDidSucceed:)`](contentkeysession(__contentkeyrequestdidsucceed_)~beab5d.md) — Tells the content key session that the response to a content key requeset was successfully processed.
