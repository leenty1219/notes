---
title: "CNInstantMessageAddress"
path: /documentation/contacts/cninstantmessageaddress
url: https://developer.apple.com/documentation/contacts/cninstantmessageaddress
kind: class
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNInstantMessageAddress

*Class*

An immutable object representing an instant message address for the contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class CNInstantMessageAddress
```

## Overview

Use the methods and properties of `CNInstantMessageAddress` to identify instant messaging addresses. Some instant message services, such as Facebook and Skype are predefined in this class. You can also specify your own instant message service using the [`init(username:service:)`](cninstantmessageaddress/init(username_service_)~9675eb.md) method.

`CNInstantMessageAddress` objects are thread-safe, and you may access their properties from any thread of your app.

## Topics

### Creating an Instant Message Address

- [`init(username:service:)`](cninstantmessageaddress/init(username_service_)~9675eb.md) — Returns a [`CNInstantMessageAddress`](cninstantmessageaddress.md) object initialized with the specified user name and service.

### Getting the Address Information

- [`service`](cninstantmessageaddress/service.md) — The name of the instant message address service.
- [`username`](cninstantmessageaddress/username.md) — The user name for instant message service address.

### Getting Localized Address Information

- [`localizedString(forKey:)`](cninstantmessageaddress/localizedstring(forkey_)~fc059f.md) — Returns a string containing the localized property name.
- [`CNInstantMessageAddressUsernameKey`](cninstantmessageaddressusernamekey.md) — Instant message address username key.
- [`CNInstantMessageAddressServiceKey`](cninstantmessageaddressservicekey.md) — Instant message address service key.

### Getting Localized Service Names

- [`localizedString(forService:)`](cninstantmessageaddress/localizedstring(forservice_)~516661.md) — Returns a string containing the localized name of the specified service.
- [`CNInstantMessageServiceAIM`](cninstantmessageserviceaim.md) — Instant message service for AIM.
- [`CNInstantMessageServiceFacebook`](cninstantmessageservicefacebook.md) — Instant message service for Facebook.
- [`CNInstantMessageServiceGaduGadu`](cninstantmessageservicegadugadu.md) — Instant message service for Gadu Gadu.
- [`CNInstantMessageServiceGoogleTalk`](cninstantmessageservicegoogletalk.md) — Instant message service for Google Talk.
- [`CNInstantMessageServiceICQ`](cninstantmessageserviceicq.md) — Instant message service for ICQ.
- [`CNInstantMessageServiceJabber`](cninstantmessageservicejabber.md) — Instant message service for Jabber.
- [`CNInstantMessageServiceMSN`](cninstantmessageservicemsn.md) — Instant message service for MSN.
- [`CNInstantMessageServiceQQ`](cninstantmessageserviceqq.md) — Instant message service for QQ.
- [`CNInstantMessageServiceSkype`](cninstantmessageserviceskype.md) — Instant message service for Skype.
- [`CNInstantMessageServiceYahoo`](cninstantmessageserviceyahoo.md) — Instant message service for Yahoo.

### Initializers

- [`init(coder:)`](cninstantmessageaddress/init(coder_)~4dd5ba.md)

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

## See Also

### Addresses

- [`CNPostalAddress`](cnpostaladdress.md) — An immutable representation of the postal address for a contact.
- [`CNMutablePostalAddress`](cnmutablepostaladdress.md) — A mutable representation of the postal address for a contact.
