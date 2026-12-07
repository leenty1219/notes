---
title: "delete(_:)"
path: /documentation/contacts/cnsaverequest/delete(_:)-8m1tc
url: https://developer.apple.com/documentation/contacts/cnsaverequest/delete(_:)-8m1tc
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# delete(_:)

*Instance Method*

Deletes a contact from the contact store.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
func delete(_ contact: CNMutableContact)
```

## Parameters

- `contact`: Contact to be delete.

## See Also

### Saving contact changes

- [`add(_:toContainerWithIdentifier:)`](add(__tocontainerwithidentifier_)-7eut4~73b9d8.md) — Adds the specified contact to the contact store.
- [`update(_:)`](update(__)-3gaig~7ef2f9.md) — Updates an existing contact in the contact store.
