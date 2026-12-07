---
title: "descriptorForRequiredKeys()"
path: /documentation/contactsui/cncontactviewcontroller/descriptorforrequiredkeys()
url: https://developer.apple.com/documentation/contactsui/cncontactviewcontroller/descriptorforrequiredkeys()
kind: method
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# descriptorForRequiredKeys()

*Type Method*

Returns the descriptor for all the keys that must be fetched on the contact before setting it on the view controller.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
class func descriptorForRequiredKeys() -> any CNKeyDescriptor
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

```swift
nonisolated class func descriptorForRequiredKeys() -> any CNKeyDescriptor
```
*Platforms: macOS*

## Return Value

Descriptor for all the keys that must be fetched.

## Discussion

Pass this descriptor to the `keysToFetch` of the [`CNContactFetchRequest`](../../contacts/cncontactfetchrequest.md) if you want to display the contact in a [`CNContactViewController`](../cncontactviewcontroller.md).
