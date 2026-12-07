---
title: "update(_:)"
path: /documentation/contacts/cnsaverequest/update(_:)-3gaig
url: https://developer.apple.com/documentation/contacts/cnsaverequest/update(_:)-3gaig
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# update(_:)

*Instance Method*

Updates an existing contact in the contact store.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
func update(_ contact: CNMutableContact)
```

## Parameters

- `contact`: The contact to update.

## Discussion

The contact to be updated must already exist in the contact store. If it does not, the update request fails, the `CNErrorCodeRecordDoesNotExist` error occurs, and the `CNErrorUserInfoAffectedRecordsKey` array is updated to contain the object. Note that the contact may be modified when the save request is executing.

## See Also

### Saving contact changes

- [`add(_:toContainerWithIdentifier:)`](add(__tocontainerwithidentifier_)-7eut4~73b9d8.md) — Adds the specified contact to the contact store.
- [`delete(_:)`](delete(__)-8m1tc~b179ed.md) — Deletes a contact from the contact store.
