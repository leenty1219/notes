---
title: "add(_:toContainerWithIdentifier:)"
path: /documentation/contacts/cnsaverequest/add(_:tocontainerwithidentifier:)-7eut4
url: https://developer.apple.com/documentation/contacts/cnsaverequest/add(_:tocontainerwithidentifier:)-7eut4
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# add(_:toContainerWithIdentifier:)

*Instance Method*

Adds the specified contact to the contact store.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
func add(_ contact: CNMutableContact, toContainerWithIdentifier identifier: String?)
```

## Parameters

- `contact`: The new contact to add.
- `identifier`: The identifier of the container to add the new contact. To add the new contact to the default container set `identifier` to `nil`.

## Discussion

This method overrides any previously made deletion requests for the contact. The new contact may be modified by executing the save request.

## See Also

### Saving contact changes

- [`update(_:)`](update(__)-3gaig~7ef2f9.md) — Updates an existing contact in the contact store.
- [`delete(_:)`](delete(__)-8m1tc~b179ed.md) — Deletes a contact from the contact store.
