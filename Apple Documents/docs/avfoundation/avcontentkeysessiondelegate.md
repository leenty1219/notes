---
title: "AVContentKeySessionDelegate"
path: /documentation/avfoundation/avcontentkeysessiondelegate
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysessiondelegate
kind: protocol
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# AVContentKeySessionDelegate

*Protocol*

A protocol that handles content key requests.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
protocol AVContentKeySessionDelegate : NSObjectProtocol, Sendable
```

## Topics

### Providing new content key requests

- [`contentKeySession(_:didProvide:)`](avcontentkeysessiondelegate/contentkeysession(__didprovide_)-3coq5~750600.md) — Provides the receiver with a new content key request object.
- [`contentKeySession(_:didProvideRenewingContentKeyRequest:)`](avcontentkeysessiondelegate/contentkeysession(__didproviderenewingcontentkeyrequest_)~06c3f7.md) — Provides the receiver with a new content key request object for the renewal of an existing content key.
- [`contentKeySession(_:didProvide:)`](avcontentkeysessiondelegate/contentkeysession(__didprovide_)-2wdgz~a10cfd.md) — Provides the receiver with a new content key request object to process a persistable content key.

### Updating and retrying content key requests

- [`contentKeySession(_:didProvide:forInitializationData:)`](avcontentkeysessiondelegate/contentkeysession(__didprovide_forinitializationdata_)~040b0a.md)
- [`contentKeySession(_:externalProtectionStatusDidChangeFor:)`](avcontentkeysessiondelegate/contentkeysession(__externalprotectionstatusdidchangefor_)~27e83f.md) — Tells the delegate when external protection state has changed.
- [`contentKeySession(_:didUpdatePersistableContentKey:forContentKeyIdentifier:)`](avcontentkeysessiondelegate/contentkeysession(__didupdatepersistablecontentkey_forcontentkeyidentifier_)~fbe825.md) — Provides the receiver with an updated persistable content key for a specific key request.
- [`contentKeySession(_:shouldRetry:reason:)`](avcontentkeysessiondelegate/contentkeysession(__shouldretry_reason_)~861d24.md) — Provides the receiver with a content key request object to retry.
- [`AVContentKeyRequest.RetryReason`](avcontentkeyrequest/retryreason.md) — The reason for asking the client to retry a content key request.
- [`contentKeySessionContentProtectionSessionIdentifierDidChange(_:)`](avcontentkeysessiondelegate/contentkeysessioncontentprotectionsessionidentifierdidchange(__)~6605f7.md) — Tells the receiver the content protection session identifier changed.
- [`contentKeySession(_:contentKeyRequest:didFailWithError:)`](avcontentkeysessiondelegate/contentkeysession(__contentkeyrequest_didfailwitherror_)~d51351.md) — Tells the receiver that the content key request failed.
- [`contentKeySession(_:contentKeyRequestDidSucceed:)`](avcontentkeysessiondelegate/contentkeysession(__contentkeyrequestdidsucceed_)~beab5d.md) — Tells the content key session that the response to a content key requeset was successfully processed.
- [`contentKeySessionDidGenerateExpiredSessionReport(_:)`](avcontentkeysessiondelegate/contentkeysessiondidgenerateexpiredsessionreport(__)~8a4b9f.md) — Notifies the sender that an expired session report has been generated.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### FairPlay streaming

- [`AVContentKeySession`](avcontentkeysession.md) — An object that creates and tracks decryption keys for media data.
- [`AVContentKey`](avcontentkey.md) — An object that represents the content key decryptor.
- [`AVContentKeySpecifier`](avcontentkeyspecifier.md) — An object that uniquely identifies a content key.
- [`AVContentKeyRequest`](avcontentkeyrequest.md) — An object that encapsulates information about a content decryption key request issued from a content key session object.
- [`AVPersistableContentKeyRequest`](avpersistablecontentkeyrequest.md) — An object that encapsulates information about a persistable content decryption key request issued from a content key session.
- [`AVContentKeyResponse`](avcontentkeyresponse.md) — An object that encapsulates information about a response to a content decryption key request.
- [`AVExternalContentProtectionStatus`](avexternalcontentprotectionstatus.md) — Constants that specify whether sufficient protection exists to display the content.
- [`AVSampleBufferAttachContentKey(_:_:_:)`](avsamplebufferattachcontentkey(______)~bc9c4d.md) — Attaches a content key to a sample buffer for the purpose of content decryption. *(deprecated)*
