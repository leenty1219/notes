---
title: "collections"
path: /documentation/authenticationservices/asimportableaccount/collections
url: https://developer.apple.com/documentation/authenticationservices/asimportableaccount/collections
kind: property
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# collections

*Instance Property*

The collections stored in this account.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
var collections: [ASImportableCollection]
```

## See Also

### Accessing account properties

- [`id`](id.md) — A unique identifier for the account.
- [`userName`](username.md) — The username associated with the account.
- [`email`](email.md) — The email address associated with this account.
- [`fullName`](fullname.md) — The full name of the account owner, if provided.
- [`ASImportableCollection`](../asimportablecollection.md) — A collection of items and subcollections for use in import and export.
- [`items`](items.md) — All items stored in the account.
- [`ASImportableItem`](../asimportableitem.md) — An item for use in import and export.
