---
title: "ASSavePasswordRequest"
path: /documentation/authenticationservices/assavepasswordrequest
url: https://developer.apple.com/documentation/authenticationservices/assavepasswordrequest
kind: class
module: Authentication Services
platforms: "iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, visionOS 26.2+"
---

# ASSavePasswordRequest

*Class*

**Availability:** iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, visionOS 26.2+

```swift
class ASSavePasswordRequest
```

## Topics

### Initializers

- [`init(coder:)`](assavepasswordrequest/init(coder_)~4dd5ba.md)
- [`init(serviceIdentifier:credential:sessionID:event:)`](assavepasswordrequest/init(serviceidentifier_credential_sessionid_event_)~f8c68f.md)
- [`init(serviceIdentifier:credential:sessionID:event:passwordKind:)`](assavepasswordrequest/init(serviceidentifier_credential_sessionid_event_passwordkind_)~23b4c9.md)
- [`init(serviceIdentifier:credential:title:sessionID:event:)`](assavepasswordrequest/init(serviceidentifier_credential_title_sessionid_event_)~cd94a4.md)
- [`init(serviceIdentifier:credential:title:sessionID:event:passwordKind:)`](assavepasswordrequest/init(serviceidentifier_credential_title_sessionid_event_passwordkind_)~0636a9.md)

### Instance Properties

- [`credential`](assavepasswordrequest/credential.md) — The credential to save.
- [`event`](assavepasswordrequest/event-swift.property.md) — The type of event that the save request represents.
- [`passwordKind`](assavepasswordrequest/passwordkind.md) — For passwordFilled events, this is the kind of password that was created.
- [`serviceIdentifier`](assavepasswordrequest/serviceidentifier.md) — The identifier of the service for which the the credential should be associated.
- [`sessionID`](assavepasswordrequest/sessionid.md) — An ID that represents a form’s session.
- [`title`](assavepasswordrequest/title.md) — A user-displayable name for the password credential to be saved.

### Enumerations

- [`ASSavePasswordRequest.Event`](assavepasswordrequest/event-swift.enum.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
