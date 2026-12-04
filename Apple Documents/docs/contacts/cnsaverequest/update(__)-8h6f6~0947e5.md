---
title: "update(_:)"
path: /documentation/contacts/cnsaverequest/update(_:)-8h6f6
url: https://developer.apple.com/documentation/contacts/cnsaverequest/update(_:)-8h6f6
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# update(_:)

*Instance Method*

Updates an existing group in the contact store.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
func update(_ group: CNMutableGroup)
```

## Parameters

- `group`: The group to update.

## Discussion

The group to be updated must already exist in the contact store. If it does not, the update request fails, the `CNErrorCodeRecordDoesNotExist` error is thrown, and the `CNErrorUserInfoAffectedRecordsKey` array is updated to contain that object.

## See Also

### Saving group changes

- [`add(_:toContainerWithIdentifier:)`](add(__tocontainerwithidentifier_)-4ikaa~3186c2.md) — Adds a group to the contact store.
- [`delete(_:)`](delete(__)-29lsm~5259c5.md) — Deletes a group from the contact store.
- [`addMember(_:to:)`](addmember(__to_)~ae8920.md) — Adds a contact as a member of a group.
- [`removeMember(_:from:)`](removemember(__from_)~8f1000.md) — Removes a contact as a member of a group.
