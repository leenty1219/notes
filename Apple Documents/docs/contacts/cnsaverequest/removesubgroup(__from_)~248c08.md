---
title: "removeSubgroup(_:from:)"
path: /documentation/contacts/cnsaverequest/removesubgroup(_:from:)
url: https://developer.apple.com/documentation/contacts/cnsaverequest/removesubgroup(_:from:)
kind: method
module: Contacts
platforms: "macOS 10.11+"
---

# removeSubgroup(_:from:)

*Instance Method*

Remove a subgroup from the specified parent group.

**Availability:** macOS 10.11+

```swift
func removeSubgroup(_ subgroup: CNGroup, from group: CNGroup)
```

## Parameters

- `subgroup`: The subgroup to remove.
- `group`: The parent group containing `subgroup`.

## Discussion

If you previously tried to add `subgroup` to `group` in the same save request, calling this method undoes that addition. The last change you make is the one that takes effect.

## See Also

### Adding and removing subgroups

- [`addSubgroup(_:to:)`](addsubgroup(__to_)~a8e0f7.md) — Add the specified group to a parent group.
