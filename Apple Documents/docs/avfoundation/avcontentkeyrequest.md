---
title: "AVContentKeyRequest"
path: /documentation/avfoundation/avcontentkeyrequest
url: https://developer.apple.com/documentation/avfoundation/avcontentkeyrequest
kind: class
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# AVContentKeyRequest

*Class*

An object that encapsulates information about a content decryption key request issued from a content key session object.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
class AVContentKeyRequest
```

## Topics

### Getting content key request data

- [`makeStreamingContentKeyRequestData(forApp:contentIdentifier:options:completionHandler:)`](avcontentkeyrequest/makestreamingcontentkeyrequestdata(forapp_contentidentifier_options_completionhandler_)~7eec48.md) — Obtains encrypted key request data for a specific combination of app and content.
- [`AVContentKeyRequestProtocolVersionsKey`](avcontentkeyrequestprotocolversionskey.md) — A key that specifies the versions of the content protection protocol supported by the application.
- [`AVContentKeyRequestRequiresValidationDataInSecureTokenKey`](avcontentkeyrequestrequiresvalidationdatainsecuretokenkey.md) — A key that requires the secure token to have extended validation data.
- [`AVContentKeyRequestRandomDeviceIdentifierSeedKey`](avcontentkeyrequestrandomdeviceidentifierseedkey.md) — Value is an NSData containing a 16-byte seed to randomize the user’s deviceID contained in the SPC blob during FairPlay key exchange
- [`AVContentKeyRequestShouldRandomizeDeviceIdentifierKey`](avcontentkeyrequestshouldrandomizedeviceidentifierkey.md) — Value is an Boolean indicating whether the user’s deviceID contained in the SPC blob during FairPlay key exchange should be randomized using a system generated seed

### Responding to the content key request

- [`processContentKeyResponse(_:)`](avcontentkeyrequest/processcontentkeyresponse(__)~dfb4b5.md) — Sends the specified content key response to the receiver for processing.
- [`processContentKeyResponseError(_:)`](avcontentkeyrequest/processcontentkeyresponseerror(__)~8398ea.md) — Tells the receiver that the app was unable to obtain a content key response.
- [`respondByRequestingPersistableContentKeyRequest()`](avcontentkeyrequest/respondbyrequestingpersistablecontentkeyrequest().md) — Tells the receiver that the app requires a persistable content key request object for processing. *(deprecated)*

### Getting content key request properties

- [`identifier`](avcontentkeyrequest/identifier.md) — The identifier for the content key.
- [`originatingRecipient`](avcontentkeyrequest/originatingrecipient.md) — The AVContentKeyRecipient which initiated this request, if any.
- [`canProvidePersistableContentKey`](avcontentkeyrequest/canprovidepersistablecontentkey.md) — The content key request used to create a persistable content key or respond to a previous request with a persistable content key.
- [`error`](avcontentkeyrequest/error.md) — The error description for a failed key request.
- [`initializationData`](avcontentkeyrequest/initializationdata.md) — The data used to obtain a key response.
- [`renewsExpiringResponseData`](avcontentkeyrequest/renewsexpiringresponsedata.md) — A Boolean value that indicates whether the content key request renews previously provided response data.
- [`status`](avcontentkeyrequest/status-swift.property.md) — The current state of the content key request.
- [`AVContentKeyRequest.Status`](avcontentkeyrequest/status-swift.enum.md) — The status for a content key request.

### Inspecting a request

- [`contentKey`](avcontentkeyrequest/contentkey.md) — The generated content key.
- [`contentKeySpecifier`](avcontentkeyrequest/contentkeyspecifier.md) — The requested content key specifier.
- [`options`](avcontentkeyrequest/options.md) — A dictionary of options used to initialize key loading.
- [`AVContentKeyRequest.RetryReason`](avcontentkeyrequest/retryreason.md) — The reason for asking the client to retry a content key request.

### Instance Properties

- [`canBeFulfilledWithAdvisoryKey`](avcontentkeyrequest/canbefulfilledwithadvisorykey.md) — Indicates whether this key request was initiated for an advisory key.

### Instance Methods

- [`makeOptionalStreamingContentKeyRequestData(forApp:contentIdentifier:options:completionHandler:)`](avcontentkeyrequest/makeoptionalstreamingcontentkeyrequestdata(forapp_contentidentifier_options_completionhandler_)~d74c64.md) — Obtains an optional content key request data for a specific combination of application and content.
- [`respondByRequestingPersistableContentKeyRequestAndReturnError()`](avcontentkeyrequest/respondbyrequestingpersistablecontentkeyrequestandreturnerror().md) — Tells the receiver that the app requires a persistable content key request object for processing.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVPersistableContentKeyRequest`](avpersistablecontentkeyrequest.md) — An object that encapsulates information about a persistable content decryption key request issued from a content key session.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### FairPlay streaming

- [`AVContentKeySession`](avcontentkeysession.md) — An object that creates and tracks decryption keys for media data.
- [`AVContentKeySessionDelegate`](avcontentkeysessiondelegate.md) — A protocol that handles content key requests.
- [`AVContentKey`](avcontentkey.md) — An object that represents the content key decryptor.
- [`AVContentKeySpecifier`](avcontentkeyspecifier.md) — An object that uniquely identifies a content key.
- [`AVPersistableContentKeyRequest`](avpersistablecontentkeyrequest.md) — An object that encapsulates information about a persistable content decryption key request issued from a content key session.
- [`AVContentKeyResponse`](avcontentkeyresponse.md) — An object that encapsulates information about a response to a content decryption key request.
- [`AVExternalContentProtectionStatus`](avexternalcontentprotectionstatus.md) — Constants that specify whether sufficient protection exists to display the content.
- [`AVSampleBufferAttachContentKey(_:_:_:)`](avsamplebufferattachcontentkey(______)~bc9c4d.md) — Attaches a content key to a sample buffer for the purpose of content decryption. *(deprecated)*
