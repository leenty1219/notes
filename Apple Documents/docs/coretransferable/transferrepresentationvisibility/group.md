---
title: "group"
path: /documentation/coretransferable/transferrepresentationvisibility/group
url: https://developer.apple.com/documentation/coretransferable/transferrepresentationvisibility/group
kind: property
module: Core Transferable
platforms: "macOS 13.0+"
---

# group

*Type Property*

The visibility level that specifies that the item is visible only to macOS apps in the same App Group.

**Availability:** macOS 13.0+

```swift
static let group: TransferRepresentationVisibility
```

## See Also

### Specifying transfer visibility

- [`all`](all.md) — The visibility level that specifies that any app or process can access the item.
- [`team`](team.md) — The visibility level that specifies that the item is visible only to apps created by the current app’s development team.
- [`ownProcess`](ownprocess.md) — The visibility level that specifies that the item is visible only within the app that’s the source of the item.
