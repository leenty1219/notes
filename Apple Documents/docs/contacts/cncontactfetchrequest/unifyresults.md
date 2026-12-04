---
title: "unifyResults"
path: /documentation/contacts/cncontactfetchrequest/unifyresults
url: https://developer.apple.com/documentation/contacts/cncontactfetchrequest/unifyresults
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# unifyResults

*Instance Property*

A Boolean value that indicates whether to return linked contacts as unified contacts.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var unifyResults: Bool { get set }
```

## Discussion

A unified contact is an aggregation of properties from a set of linked individual contacts. When the value of this property is [`true`](../../swift/true.md), the fetch returns unified contacts; otherwise, it returns individual contacts. The default value of this property is [`true`](../../swift/true.md).

## See Also

### Configuring the Fetch Options

- [`mutableObjects`](mutableobjects.md) — A Boolean value that indicates whether to return mutable contacts.
- [`sortOrder`](sortorder.md) — The sort order for contacts.
- [`CNContactSortOrder`](../cncontactsortorder.md) — Indicates the sorting order for contacts.
