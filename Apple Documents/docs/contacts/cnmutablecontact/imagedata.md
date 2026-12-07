---
title: "imageData"
path: /documentation/contacts/cnmutablecontact/imagedata
url: https://developer.apple.com/documentation/contacts/cnmutablecontact/imagedata
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# imageData

*Instance Property*

The profile picture of a contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var imageData: Data? { get set }
```

## Discussion

It is recommended that you fetch this property only when you need to access its value, such as when you need to display the contact’s profile picture.
