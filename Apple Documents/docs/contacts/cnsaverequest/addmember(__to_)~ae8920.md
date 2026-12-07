---
title: "addMember(_:to:)"
path: /documentation/contacts/cnsaverequest/addmember(_:to:)
url: https://developer.apple.com/documentation/contacts/cnsaverequest/addmember(_:to:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# addMember(_:to:)

*Instance Method*

Adds a contact as a member of a group.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
func addMember(_ contact: CNContact, to group: CNGroup)
```

## Parameters

- `contact`: The contact to add to the group membership.
- `group`: The group to add the contact to its membership.

## Discussion

This method overrides any previously made remove membership request on the contact from the group.

## See Also

### Saving group changes

- [`add(_:toContainerWithIdentifier:)`](add(__tocontainerwithidentifier_)-4ikaa~3186c2.md) — Adds a group to the contact store.
- [`update(_:)`](update(__)-8h6f6~0947e5.md) — Updates an existing group in the contact store.
- [`delete(_:)`](delete(__)-29lsm~5259c5.md) — Deletes a group from the contact store.
- [`removeMember(_:from:)`](removemember(__from_)~8f1000.md) — Removes a contact as a member of a group.
