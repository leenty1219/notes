---
title: "BadgeProminence"
path: /documentation/swiftui/badgeprominence
url: https://developer.apple.com/documentation/swiftui/badgeprominence
kind: struct
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# BadgeProminence

*Structure*

The visual prominence of a badge.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
struct BadgeProminence
```

## Overview

Badges can be used for different kinds of information, from the passive number of items in a container to the number of required actions. The prominence of badges in Lists can be adjusted to reflect this and be made to draw more or less attention to themselves.

Badges will default to `standard` prominence unless specified.

The following example shows a [`List`](list.md) displaying a list of folders with an informational badge with lower prominence, showing the number of items in the folder.

```swift
List(folders) { folder in
    Text(folder.name)
        .badge(folder.numberOfItems)
}
.badgeProminence(.decreased)
```

## Topics

### Getting background prominence

- [`standard`](badgeprominence/standard.md) — The standard level of prominence for a badge.
- [`increased`](badgeprominence/increased.md) — The highest level of prominence for a badge.
- [`decreased`](badgeprominence/decreased.md) — The lowest level of prominence for a badge.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Displaying a badge on a list item

- [`badge(_:)`](view/badge(__)~b173f1.md) — Generates a badge for the view from a localized string resource.
- [`badgeProminence(_:)`](view/badgeprominence(__)~511faa.md) — Specifies the prominence of badges created by this view.
- [`badgeProminence`](environmentvalues/badgeprominence.md) — The prominence to apply to badges associated with this environment.
