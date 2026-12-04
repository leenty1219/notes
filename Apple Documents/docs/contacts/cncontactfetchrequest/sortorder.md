---
title: "sortOrder"
path: /documentation/contacts/cncontactfetchrequest/sortorder
url: https://developer.apple.com/documentation/contacts/cncontactfetchrequest/sortorder
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# sortOrder

*Instance Property*

The sort order for contacts.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var sortOrder: CNContactSortOrder { get set }
```

## Discussion

The default sort order is `CNContactSortOrderNone`.

## See Also

### Configuring the Fetch Options

- [`mutableObjects`](mutableobjects.md) — A Boolean value that indicates whether to return mutable contacts.
- [`unifyResults`](unifyresults.md) — A Boolean value that indicates whether to return linked contacts as unified contacts.
- [`CNContactSortOrder`](../cncontactsortorder.md) — Indicates the sorting order for contacts.
