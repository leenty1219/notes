---
title: "ownProcess"
path: /documentation/coretransferable/transferrepresentationvisibility/ownprocess
url: https://developer.apple.com/documentation/coretransferable/transferrepresentationvisibility/ownprocess
kind: property
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# ownProcess

*Type Property*

The visibility level that specifies that the item is visible only within the app that’s the source of the item.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static let ownProcess: TransferRepresentationVisibility
```

## See Also

### Specifying transfer visibility

- [`all`](all.md) — The visibility level that specifies that any app or process can access the item.
- [`team`](team.md) — The visibility level that specifies that the item is visible only to apps created by the current app’s development team.
- [`group`](group.md) — The visibility level that specifies that the item is visible only to macOS apps in the same App Group.
