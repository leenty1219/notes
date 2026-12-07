---
title: "socialProfiles"
path: /documentation/contacts/cncontact/socialprofiles
url: https://developer.apple.com/documentation/contacts/cncontact/socialprofiles
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# socialProfiles

*Instance Property*

An array of labeled social profiles for a contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var socialProfiles: [CNLabeledValue<CNSocialProfile>] { get }
```

## Discussion

This property is an array of [`CNLabeledValue`](../cnlabeledvalue.md) objects, each of which has a label and a [`CNSocialProfile`](../cnsocialprofile.md) value.
