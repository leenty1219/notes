---
title: "Item class keys and values"
path: /documentation/security/item-class-keys-and-values
url: https://developer.apple.com/documentation/security/item-class-keys-and-values
kind: collectionGroup
module: Security
---

# Item class keys and values

*API Collection*

Specify the class of a keychain item.

## Overview

Keychain items come in a variety of classes according to the kind of data they hold, such as passwords, cryptographic keys, and certificates. The item’s class dictates which attributes apply and enables the system to decide whether to encrypt the data. For example, the system encrypts passwords, but not certificates because they aren’t secret.

Use the key and one of the corresponding values listed here to specify the class for a new item you create with a call to the [`SecItemAdd(_:_:)`](secitemadd(____)~721a68.md) function by placing the key/value pair in the `attributes` dictionary.

Later, use this same pair in the `query` dictionary when searching for an item with one of the [`SecItemCopyMatching(_:_:)`](secitemcopymatching(____)~7979b8.md), [`SecItemUpdate(_:_:)`](secitemupdate(____)~31d8b0.md), or [`SecItemDelete(_:)`](secitemdelete(__)~05ebf8.md) functions.

## Topics

### Item class keys

- [`kSecClass`](ksecclass.md) — A dictionary key whose value is the item’s class.

### Item class values

- [`kSecClassGenericPassword`](ksecclassgenericpassword.md) — The value that indicates a generic password item.
- [`kSecClassInternetPassword`](ksecclassinternetpassword.md) — The value that indicates an Internet password item.
- [`kSecClassCertificate`](ksecclasscertificate.md) — The value that indicates a certificate item.
- [`kSecClassKey`](ksecclasskey.md) — The value that indicates a cryptographic key item.
- [`kSecClassIdentity`](ksecclassidentity.md) — The value that indicates an identity item.
