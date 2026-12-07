---
title: "TransferRepresentationVisibility"
path: /documentation/coretransferable/transferrepresentationvisibility
url: https://developer.apple.com/documentation/coretransferable/transferrepresentationvisibility
kind: struct
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# TransferRepresentationVisibility

*Structure*

The visibility levels that specify the kinds of apps and processes that can see an item in transit.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct TransferRepresentationVisibility
```

## Topics

### Specifying transfer visibility

- [`all`](transferrepresentationvisibility/all.md) — The visibility level that specifies that any app or process can access the item.
- [`team`](transferrepresentationvisibility/team.md) — The visibility level that specifies that the item is visible only to apps created by the current app’s development team.
- [`group`](transferrepresentationvisibility/group.md) — The visibility level that specifies that the item is visible only to macOS apps in the same App Group.
- [`ownProcess`](transferrepresentationvisibility/ownprocess.md) — The visibility level that specifies that the item is visible only within the app that’s the source of the item.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Transfer customization

- [`ProxyRepresentation`](proxyrepresentation.md) — A transfer representation that uses another type’s transfer representation as its own.
