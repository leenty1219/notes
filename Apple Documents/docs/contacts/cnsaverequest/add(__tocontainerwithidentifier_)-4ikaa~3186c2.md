---
title: "add(_:toContainerWithIdentifier:)"
path: /documentation/contacts/cnsaverequest/add(_:tocontainerwithidentifier:)-4ikaa
url: https://developer.apple.com/documentation/contacts/cnsaverequest/add(_:tocontainerwithidentifier:)-4ikaa
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# add(_:toContainerWithIdentifier:)

*Instance Method*

Adds a group to the contact store.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
func add(_ group: CNMutableGroup, toContainerWithIdentifier identifier: String?)
```

## Parameters

- `group`: The group to add.
- `identifier`: The identifier of the container to add the new group. To add the new group to the default container, set `identifier` to `nil`.

## Discussion

This method overrides any previously made delete request for the group.

## See Also

### Saving group changes

- [`update(_:)`](update(__)-8h6f6~0947e5.md) — Updates an existing group in the contact store.
- [`delete(_:)`](delete(__)-29lsm~5259c5.md) — Deletes a group from the contact store.
- [`addMember(_:to:)`](addmember(__to_)~ae8920.md) — Adds a contact as a member of a group.
- [`removeMember(_:from:)`](removemember(__from_)~8f1000.md) — Removes a contact as a member of a group.
