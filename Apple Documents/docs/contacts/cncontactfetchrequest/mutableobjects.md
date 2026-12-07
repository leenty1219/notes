---
title: "mutableObjects"
path: /documentation/contacts/cncontactfetchrequest/mutableobjects
url: https://developer.apple.com/documentation/contacts/cncontactfetchrequest/mutableobjects
kind: property
module: Contacts
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, visionOS 1.0+, watchOS 3.0+"
---

# mutableObjects

*Instance Property*

A Boolean value that indicates whether to return mutable contacts.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, visionOS 1.0+, watchOS 3.0+

```swift
var mutableObjects: Bool { get set }
```

## Discussion

When the value of this property is [`true`](../../swift/true.md), the fetch returns [`CNMutableContact`](../cnmutablecontact.md) objects; otherwise it returns [`CNContact`](../cncontact.md) objects. The default value of this property is [`false`](../../swift/false.md).

## See Also

### Configuring the Fetch Options

- [`unifyResults`](unifyresults.md) — A Boolean value that indicates whether to return linked contacts as unified contacts.
- [`sortOrder`](sortorder.md) — The sort order for contacts.
- [`CNContactSortOrder`](../cncontactsortorder.md) — Indicates the sorting order for contacts.
