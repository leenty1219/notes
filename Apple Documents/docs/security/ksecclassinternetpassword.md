---
title: "kSecClassInternetPassword"
path: /documentation/security/ksecclassinternetpassword
url: https://developer.apple.com/documentation/security/ksecclassinternetpassword
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kSecClassInternetPassword

*Global Variable*

The value that indicates an Internet password item.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kSecClassInternetPassword: CFString
```

## Discussion

The following keychain item attributes form the composite primary key of an Internet password item:

- [`kSecAttrAccessGroup`](ksecattraccessgroup.md) (on macOS, this key only applies if you set [`kSecUseDataProtectionKeychain`](ksecusedataprotectionkeychain.md) or [`kSecAttrSynchronizable`](ksecattrsynchronizable.md) to [`true`](../swift/true.md))
- [`kSecAttrAccount`](ksecattraccount.md)
- [`kSecAttrAuthenticationType`](ksecattrauthenticationtype.md)
- [`kSecAttrPath`](ksecattrpath.md)
- [`kSecAttrPort`](ksecattrport.md)
- [`kSecAttrProtocol`](ksecattrprotocol.md)
- [`kSecAttrSecurityDomain`](ksecattrsecuritydomain.md)
- [`kSecAttrServer`](ksecattrserver.md)
- [`kSecAttrSynchronizable`](ksecattrsynchronizable.md)

Calls to [`SecItemAdd(_:_:)`](secitemadd(____)~721a68.md) that add an Internet password item with the same values for all of these attributes as an existing item result in [`errSecDuplicateItem`](errsecduplicateitem.md).

The following keychain item attributes apply to an Internet password item, and don’t form part of its composite primary key:

- [`kSecAttrAccess`](ksecattraccess.md) (macOS only)
- [`kSecAttrAccessible`](ksecattraccessible.md) (on macOS, this key only applies if you set [`kSecUseDataProtectionKeychain`](ksecusedataprotectionkeychain.md) or [`kSecAttrSynchronizable`](ksecattrsynchronizable.md) to [`true`](../swift/true.md))
- [`kSecAttrCreationDate`](ksecattrcreationdate.md)
- [`kSecAttrModificationDate`](ksecattrmodificationdate.md)
- [`kSecAttrDescription`](ksecattrdescription.md)
- [`kSecAttrComment`](ksecattrcomment.md)
- [`kSecAttrCreator`](ksecattrcreator.md)
- [`kSecAttrType`](ksecattrtype.md)
- [`kSecAttrLabel`](ksecattrlabel.md)
- [`kSecAttrIsInvisible`](ksecattrisinvisible.md)
- [`kSecAttrIsNegative`](ksecattrisnegative.md)
