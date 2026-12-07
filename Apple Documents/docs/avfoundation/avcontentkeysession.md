---
title: "AVContentKeySession"
path: /documentation/avfoundation/avcontentkeysession
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysession
kind: class
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# AVContentKeySession

*Class*

An object that creates and tracks decryption keys for media data.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
class AVContentKeySession
```

## Topics

### Creating a session

- [`init(keySystem:)`](avcontentkeysession/init(keysystem_)~26caca.md) — Creates a content key session to manage a collection of content decryption keys.
- [`init(keySystem:storageDirectoryAt:)`](avcontentkeysession/init(keysystem_storagedirectoryat_)~275de3.md) — Creates a content key session to manage a collection of content decryption keys; points to a directory that stores abnormal session termination reports.

### Inspecting the session

- [`keySystem`](avcontentkeysession/keysystem.md) — The type of key system used to retrieve keys.
- [`AVContentKeySystem`](avcontentkeysystem.md) — A key-delivery method for a content key session.
- [`storageURL`](avcontentkeysession/storageurl.md) — A URL that points to a writable storage directory.

### Managing the delegate object

- [`setDelegate(_:queue:)`](avcontentkeysession/setdelegate(__queue_)~ff6015.md) — Sets the session’s delegate object and the dispatch queue on which to call the delegate’s methods.
- [`delegate`](avcontentkeysession/delegate.md) — The content key session’s delegate object.
- [`delegateQueue`](avcontentkeysession/delegatequeue.md) — The dispatch queue the session uses to invoke delegate callbacks.

### Managing content key recipients

- [`contentKeyRecipients`](avcontentkeysession/contentkeyrecipients.md) — An array of content key recipients.
- [`AVContentKeyRecipient`](avcontentkeyrecipient.md) — A protocol for requiring decryption keys for media data.
- [`addContentKeyRecipient(_:)`](avcontentkeysession/addcontentkeyrecipient(__)~c721b2.md) — Tells the delegate that the specified recipient should have access to the decryption keys loaded with the session.
- [`removeContentKeyRecipient(_:)`](avcontentkeysession/removecontentkeyrecipient(__)~45d986.md) — Tells the delegate to remove the specified recipient.

### Processing requests

- [`processContentKeyRequest(withIdentifier:initializationData:options:)`](avcontentkeysession/processcontentkeyrequest(withidentifier_initializationdata_options_)~c4e1c6.md) — Tells the delegate to start loading the content decryption key with the specified identifier and initialization data.

### Managing expiration

- [`expire()`](avcontentkeysession/expire().md) — Tells the delegate that the session expired as the result of normal, intentional processes.
- [`makeSecureTokenForExpirationDate(ofPersistableContentKey:completionHandler:)`](avcontentkeysession/makesecuretokenforexpirationdate(ofpersistablecontentkey_completionhandler_)~2fd184.md) — Creates a secure server playback context that the client sends to the key server to get an expiration date for the given persistable content key data.
- [`renewExpiringResponseData(for:)`](avcontentkeysession/renewexpiringresponsedata(for_)~326e38.md) — Tells the delegate that previously provided response data for a content key request is about to expire.
- [`contentProtectionSessionIdentifier`](avcontentkeysession/contentprotectionsessionidentifier.md) — The identifier for the current content protection session.

### Invalidating content keys

- [`invalidatePersistableContentKey(_:options:completionHandler:)`](avcontentkeysession/invalidatepersistablecontentkey(__options_completionhandler_)~508ddf.md) — Invalidates the persistable content key and creates a secure server playback context (SPC) to verify the outcome of an invalidation request.
- [`invalidateAllPersistableContentKeys(forApp:options:completionHandler:)`](avcontentkeysession/invalidateallpersistablecontentkeys(forapp_options_completionhandler_)~1d9718.md) — Invalidates all of an app’s persistable content keys and creates a secure server playback context (SPC) to verify the outcome of an invalidation request.
- [`AVContentKeySessionServerPlaybackContextOption`](avcontentkeysessionserverplaybackcontextoption.md) — Options for specifying additional information for generating server playback context (SPC).

### Handling expired session reports

- [`pendingExpiredSessionReports(withAppIdentifier:storageDirectoryAt:)`](avcontentkeysession/pendingexpiredsessionreports(withappidentifier_storagedirectoryat_)~4c83b8.md) — Returns the expired session reports for content key sessions created with the specified app identifier.
- [`removePendingExpiredSessionReports(_:withAppIdentifier:storageDirectoryAt:)`](avcontentkeysession/removependingexpiredsessionreports(__withappidentifier_storagedirectoryat_)~499077.md) — Removes expired session reports from storage.

### Initializers

- [`init(keySystem:storageDirectoryAtURL:)`](avcontentkeysession/init(keysystem_storagedirectoryaturl_)~bf0bcc.md)

### Instance Properties

- [`supportsAdvisoryKeys`](avcontentkeysession/supportsadvisorykeys.md) — Boolean indicating whether advisory keys are enabled on the client.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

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

- [`AVContentKeySessionDelegate`](avcontentkeysessiondelegate.md) — A protocol that handles content key requests.
- [`AVContentKey`](avcontentkey.md) — An object that represents the content key decryptor.
- [`AVContentKeySpecifier`](avcontentkeyspecifier.md) — An object that uniquely identifies a content key.
- [`AVContentKeyRequest`](avcontentkeyrequest.md) — An object that encapsulates information about a content decryption key request issued from a content key session object.
- [`AVPersistableContentKeyRequest`](avpersistablecontentkeyrequest.md) — An object that encapsulates information about a persistable content decryption key request issued from a content key session.
- [`AVContentKeyResponse`](avcontentkeyresponse.md) — An object that encapsulates information about a response to a content decryption key request.
- [`AVExternalContentProtectionStatus`](avexternalcontentprotectionstatus.md) — Constants that specify whether sufficient protection exists to display the content.
- [`AVSampleBufferAttachContentKey(_:_:_:)`](avsamplebufferattachcontentkey(______)~bc9c4d.md) — Attaches a content key to a sample buffer for the purpose of content decryption. *(deprecated)*
