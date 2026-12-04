---
title: "CNSocialProfile"
path: /documentation/contacts/cnsocialprofile
url: https://developer.apple.com/documentation/contacts/cnsocialprofile
kind: class
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNSocialProfile

*Class*

An immutable object that represents one of the user’s social profiles.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class CNSocialProfile
```

## Overview

Some social profile services, such as Facebook and Twitter, are predefined in this class. You can also specify your own social profile service with the [`init(urlString:username:userIdentifier:service:)`](cnsocialprofile/init(urlstring_username_useridentifier_service_)~8ef109.md) method.

`CNSocialProfile` objects are thread-safe, and you may access their properties from any thread of your app.

## Topics

### Creating a Social Profile Object

- [`init(urlString:username:userIdentifier:service:)`](cnsocialprofile/init(urlstring_username_useridentifier_service_)~8ef109.md) — Initializes a new social profile object with the specified URL.

### Getting Social Profile Information

- [`username`](cnsocialprofile/username.md) — The user name for the social profile.
- [`service`](cnsocialprofile/service.md) — The social profile’s service name.
- [`urlString`](cnsocialprofile/urlstring.md) — The URL associated with the social profile.
- [`userIdentifier`](cnsocialprofile/useridentifier.md) — The service’s user identifier associated with the social profile.

### Getting Localized User Profile Information

- [`localizedString(forKey:)`](cnsocialprofile/localizedstring(forkey_)~fc059f.md) — Returns the localized name of the property for the specified key.
- [`CNSocialProfileUsernameKey`](cnsocialprofileusernamekey.md) — The social profile user name.
- [`CNSocialProfileServiceKey`](cnsocialprofileservicekey.md) — The social profile service.
- [`CNSocialProfileURLStringKey`](cnsocialprofileurlstringkey.md) — The social profile URL.
- [`CNSocialProfileUserIdentifierKey`](cnsocialprofileuseridentifierkey.md) — The social profile user identifier.

### Getting Localized Service Names

- [`localizedString(forService:)`](cnsocialprofile/localizedstring(forservice_)~516661.md) — Returns the localized name of the specified service.
- [`CNSocialProfileServiceFacebook`](cnsocialprofileservicefacebook.md) — The Facebook social profile service.
- [`CNSocialProfileServiceFlickr`](cnsocialprofileserviceflickr.md) — The Flickr social profile service.
- [`CNSocialProfileServiceGameCenter`](cnsocialprofileservicegamecenter.md) — The Game Center social profile service.
- [`CNSocialProfileServiceLinkedIn`](cnsocialprofileservicelinkedin.md) — The LinkedIn social profile service.
- [`CNSocialProfileServiceMySpace`](cnsocialprofileservicemyspace.md) — The MySpace social profile service.
- [`CNSocialProfileServiceSinaWeibo`](cnsocialprofileservicesinaweibo.md) — The Sina Weibo social profile service.
- [`CNSocialProfileServiceTencentWeibo`](cnsocialprofileservicetencentweibo.md) — The Tencent Weibo social profile service.
- [`CNSocialProfileServiceTwitter`](cnsocialprofileservicetwitter.md) — The Twitter social profile service.
- [`CNSocialProfileServiceYelp`](cnsocialprofileserviceyelp.md) — The Yelp social profile service.

### Initializers

- [`init(coder:)`](cnsocialprofile/init(coder_)~4dd5ba.md)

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
