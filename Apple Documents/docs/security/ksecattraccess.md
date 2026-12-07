---
title: "kSecAttrAccess"
path: /documentation/security/ksecattraccess
url: https://developer.apple.com/documentation/security/ksecattraccess
kind: var
module: Security
platforms: "macOS 10.7+"
---

# kSecAttrAccess

*Global Variable*

A key with a value that indicates access control list settings for the item.

**Availability:** macOS 10.7+

```swift
let kSecAttrAccess: CFString
```

## Discussion

The corresponding value is a [`SecAccess`](secaccess.md) instance that describes the access control settings for this item. Create an access instance by calling the [`SecAccessCreate(_:_:_:)`](secaccesscreate(______)~18dfff.md) method. For more information, see [Access Control Lists](access-control-lists.md).

Use this attribute to set an access instance when you:

- Create a keychain item, by adding the `kSecAttrAccess` key to the dictionary you pass to [`SecItemAdd(_:_:)`](secitemadd(____)~721a68.md).
- Modify a keychain item, by adding the `kSecAttrAccess` key to the dictionary you pass as the second parameter to [`SecItemUpdate(_:_:)`](secitemupdate(____)~31d8b0.md).

You can’t use this attribute to:

- Search for an item by its access instance; for example, by adding `kSecAttrAccess` to the dictionary you pass as the first parameter to [`SecItemUpdate(_:_:)`](secitemupdate(____)~31d8b0.md). [`SecItemUpdate(_:_:)`](secitemupdate(____)~31d8b0.md) and [`SecItemCopyMatching(_:_:)`](secitemcopymatching(____)~7979b8.md) ignore this key when searching for keychain items.
- Get an item’s access instance with [`SecItemCopyMatching(_:_:)`](secitemcopymatching(____)~7979b8.md). To get an item’s access instance, call [`SecKeychainItemCopyAccess(_:_:)`](seckeychainitemcopyaccess(____)~ef29ee.md).

> **Important**
>
>  This attribute is mutually exclusive with the [`kSecAttrAccessControl`](ksecattraccesscontrol.md) attribute. Also, it only applies to keychain items stored in macOS that don’t have one or both of the [`kSecAttrSynchronizable`](ksecattrsynchronizable.md) or [`kSecUseDataProtectionKeychain`](ksecusedataprotectionkeychain.md) keys set to `true`. For information on access control for other keychain items, see [Sharing access to keychain items among a collection of apps](sharing-access-to-keychain-items-among-a-collection-of-apps.md).
