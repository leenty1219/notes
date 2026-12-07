---
title: "AlternatingRowBackgroundBehavior"
path: /documentation/swiftui/alternatingrowbackgroundbehavior
url: https://developer.apple.com/documentation/swiftui/alternatingrowbackgroundbehavior
kind: struct
module: SwiftUI
platforms: "macOS 14.0+"
---

# AlternatingRowBackgroundBehavior

*Structure*

The styling of views with respect to alternating row backgrounds.

**Availability:** macOS 14.0+

```swift
struct AlternatingRowBackgroundBehavior
```

## Overview

Use values of this type with the [`alternatingRowBackgrounds(_:)`](view/alternatingrowbackgrounds(__)~dff105.md) modifier.

## Topics

### Getting alternating row background behavior

- [`automatic`](alternatingrowbackgroundbehavior/automatic.md) — The automatic alternating row background behavior.
- [`enabled`](alternatingrowbackgroundbehavior/enabled.md) — Alternating rows will be enabled for applicable views.
- [`disabled`](alternatingrowbackgroundbehavior/disabled.md) — Alternating rows will be disabled for applicable views.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring backgrounds

- [`listRowBackground(_:)`](view/listrowbackground(__)~66253d.md) — Places a custom background view behind a list row item.
- [`alternatingRowBackgrounds(_:)`](view/alternatingrowbackgrounds(__)~dff105.md) — Overrides whether lists and tables in this view have alternating row backgrounds.
- [`backgroundProminence`](environmentvalues/backgroundprominence.md) — The prominence of the background underneath views associated with this environment.
- [`BackgroundProminence`](backgroundprominence.md) — The prominence of backgrounds underneath other views.
