---
title: "addSubgroup(_:to:)"
path: /documentation/contacts/cnsaverequest/addsubgroup(_:to:)
url: https://developer.apple.com/documentation/contacts/cnsaverequest/addsubgroup(_:to:)
kind: method
module: Contacts
platforms: "macOS 10.11+"
---

# addSubgroup(_:to:)

*Instance Method*

Add the specified group to a parent group.

**Availability:** macOS 10.11+

```swift
func addSubgroup(_ subgroup: CNGroup, to group: CNGroup)
```

## Parameters

- `subgroup`: The subgroup to add.
- `group`: The parent group in which to add `subgroup`.

## Discussion

If you previously tried to remove `subgroup` from `group` in the same save request, calling this method undoes that removal. The last change you make is the one that takes effect.

## See Also

### Adding and removing subgroups

- [`removeSubgroup(_:from:)`](removesubgroup(__from_)~248c08.md) — Remove a subgroup from the specified parent group.
