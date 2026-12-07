---
title: "predicate"
path: /documentation/contacts/cncontactfetchrequest/predicate
url: https://developer.apple.com/documentation/contacts/cncontactfetchrequest/predicate
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# predicate

*Instance Property*

The predicate to match contacts against.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
@NSCopying var predicate: NSPredicate? { get set }
```

## Discussion

Set the value of this property to `nil` to match all contacts or use the search predicates in [`CNContact`](../cncontact.md). Compound predicates are not supported.
