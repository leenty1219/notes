---
title: "items"
path: /documentation/authenticationservices/asimportableaccount/items
url: https://developer.apple.com/documentation/authenticationservices/asimportableaccount/items
kind: property
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# items

*Instance Property*

All items stored in the account.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
var items: [ASImportableItem]
```

## See Also

### Accessing account properties

- [`id`](id.md) — A unique identifier for the account.
- [`userName`](username.md) — The username associated with the account.
- [`email`](email.md) — The email address associated with this account.
- [`fullName`](fullname.md) — The full name of the account owner, if provided.
- [`collections`](collections.md) — The collections stored in this account.
- [`ASImportableCollection`](../asimportablecollection.md) — A collection of items and subcollections for use in import and export.
- [`ASImportableItem`](../asimportableitem.md) — An item for use in import and export.
