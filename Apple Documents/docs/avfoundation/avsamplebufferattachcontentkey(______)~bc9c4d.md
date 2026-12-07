---
title: "AVSampleBufferAttachContentKey(_:_:_:)"
path: /documentation/avfoundation/avsamplebufferattachcontentkey(_:_:_:)
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferattachcontentkey(_:_:_:)
kind: func
module: AVFoundation
platforms: "iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 14.5+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 1.0+ (deprecated 27.0)"
---

# AVSampleBufferAttachContentKey(_:_:_:)

*Function*

Attaches a content key to a sample buffer for the purpose of content decryption.

**Availability:** iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 14.5+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 1.0+ (deprecated 27.0)

```swift
func AVSampleBufferAttachContentKey(_ sbuf: CMSampleBuffer, _ contentKey: AVContentKey, _ outError: NSErrorPointer) -> Bool
```

## Parameters

- `sbuf`: The sample buffer to which to attach the content key.
- `contentKey`: The content key to attach.
- `outError`: An error pointer. If a failure occurs, the system sets the pointer to an error object that describes the details of the failure.

## Return Value

A Boolean value that indicates whether the attachment is successful.

## See Also

### FairPlay streaming

- [`AVContentKeySession`](avcontentkeysession.md) — An object that creates and tracks decryption keys for media data.
- [`AVContentKeySessionDelegate`](avcontentkeysessiondelegate.md) — A protocol that handles content key requests.
- [`AVContentKey`](avcontentkey.md) — An object that represents the content key decryptor.
- [`AVContentKeySpecifier`](avcontentkeyspecifier.md) — An object that uniquely identifies a content key.
- [`AVContentKeyRequest`](avcontentkeyrequest.md) — An object that encapsulates information about a content decryption key request issued from a content key session object.
- [`AVPersistableContentKeyRequest`](avpersistablecontentkeyrequest.md) — An object that encapsulates information about a persistable content decryption key request issued from a content key session.
- [`AVContentKeyResponse`](avcontentkeyresponse.md) — An object that encapsulates information about a response to a content decryption key request.
- [`AVExternalContentProtectionStatus`](avexternalcontentprotectionstatus.md) — Constants that specify whether sufficient protection exists to display the content.
