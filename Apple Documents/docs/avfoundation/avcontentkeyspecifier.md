---
title: "AVContentKeySpecifier"
path: /documentation/avfoundation/avcontentkeyspecifier
url: https://developer.apple.com/documentation/avfoundation/avcontentkeyspecifier
kind: class
module: AVFoundation
platforms: "iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 7.4+"
---

# AVContentKeySpecifier

*Class*

An object that uniquely identifies a content key.

**Availability:** iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 7.4+

```swift
class AVContentKeySpecifier
```

## Topics

### Creating a specifier

- [`init(forKeySystem:identifier:options:)`](avcontentkeyspecifier/init(forkeysystem_identifier_options_)~0860aa.md) — Creates a content key specifier.

### Inspecting a specifier

- [`identifier`](avcontentkeyspecifier/identifier.md) — The container and protocol-specific key identifier.
- [`keySystem`](avcontentkeyspecifier/keysystem.md) — The key system that generates content keys.
- [`options`](avcontentkeyspecifier/options.md) — A dictionary of options with which you initialized the specifier.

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

- [`AVContentKeySession`](avcontentkeysession.md) — An object that creates and tracks decryption keys for media data.
- [`AVContentKeySessionDelegate`](avcontentkeysessiondelegate.md) — A protocol that handles content key requests.
- [`AVContentKey`](avcontentkey.md) — An object that represents the content key decryptor.
- [`AVContentKeyRequest`](avcontentkeyrequest.md) — An object that encapsulates information about a content decryption key request issued from a content key session object.
- [`AVPersistableContentKeyRequest`](avpersistablecontentkeyrequest.md) — An object that encapsulates information about a persistable content decryption key request issued from a content key session.
- [`AVContentKeyResponse`](avcontentkeyresponse.md) — An object that encapsulates information about a response to a content decryption key request.
- [`AVExternalContentProtectionStatus`](avexternalcontentprotectionstatus.md) — Constants that specify whether sufficient protection exists to display the content.
- [`AVSampleBufferAttachContentKey(_:_:_:)`](avsamplebufferattachcontentkey(______)~bc9c4d.md) — Attaches a content key to a sample buffer for the purpose of content decryption. *(deprecated)*
