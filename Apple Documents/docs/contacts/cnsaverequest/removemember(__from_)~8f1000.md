---
title: "removeMember(_:from:)"
path: /documentation/contacts/cnsaverequest/removemember(_:from:)
url: https://developer.apple.com/documentation/contacts/cnsaverequest/removemember(_:from:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# removeMember(_:from:)

*Instance Method*

Removes a contact as a member of a group.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
func removeMember(_ contact: CNContact, from group: CNGroup)
```

## Parameters

- `contact`: The contact to remove from the group membership.
- `group`: The group to remove the contact from its membership.

## Discussion

This method removes the contact from the group, but does not delete it from the contact store. This method overrides any previously made add membership request on the contact to the group.

## See Also

### Saving group changes

- [`add(_:toContainerWithIdentifier:)`](add(__tocontainerwithidentifier_)-4ikaa~3186c2.md) — Adds a group to the contact store.
- [`update(_:)`](update(__)-8h6f6~0947e5.md) — Updates an existing group in the contact store.
- [`delete(_:)`](delete(__)-29lsm~5259c5.md) — Deletes a group from the contact store.
- [`addMember(_:to:)`](addmember(__to_)~ae8920.md) — Adds a contact as a member of a group.
