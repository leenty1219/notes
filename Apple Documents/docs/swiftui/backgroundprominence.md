---
title: "BackgroundProminence"
path: /documentation/swiftui/backgroundprominence
url: https://developer.apple.com/documentation/swiftui/backgroundprominence
kind: struct
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# BackgroundProminence

*Structure*

The prominence of backgrounds underneath other views.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct BackgroundProminence
```

## Overview

Background prominence should influence foreground styling to maintain sufficient contrast against the background. For example, selected rows in a `List` and `Table` can have increased prominence backgrounds with accent color fills when focused; the foreground content above the background should be adjusted to reflect that level of prominence.

This can be read and written for views with the `EnvironmentValues.backgroundProminence` property.

## Topics

### Getting background prominence

- [`standard`](backgroundprominence/standard.md) — The standard prominence of a background
- [`increased`](backgroundprominence/increased.md) — A more prominent background that likely requires some changes to the views above it.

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
- [`AlternatingRowBackgroundBehavior`](alternatingrowbackgroundbehavior.md) — The styling of views with respect to alternating row backgrounds.
- [`backgroundProminence`](environmentvalues/backgroundprominence.md) — The prominence of the background underneath views associated with this environment.
