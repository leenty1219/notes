---
title: "AccessibilityHeadingLevel"
path: /documentation/swiftui/accessibilityheadinglevel
url: https://developer.apple.com/documentation/swiftui/accessibilityheadinglevel
kind: enum
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AccessibilityHeadingLevel

*Enumeration*

The hierarchy of a heading in relation to other headings.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen enum AccessibilityHeadingLevel
```

## Overview

Assistive technologies can use this to improve a user’s navigation through multiple headings. When users navigate through top level headings they expect the content for each heading to be unrelated.

For example, you can categorize a list of available products into sections, like Fruits and Vegetables. With only top level headings, this list requires no heading hierarchy, and you use the [`AccessibilityHeadingLevel.unspecified`](accessibilityheadinglevel/unspecified.md) heading level. On the other hand, if sections contain subsections, like if the Fruits section has subsections for varieties of Apples, Pears, and so on, you apply the [`AccessibilityHeadingLevel.h1`](accessibilityheadinglevel/h1.md) level to Fruits and Vegetables, and the [`AccessibilityHeadingLevel.h2`](accessibilityheadinglevel/h2.md) level to Apples and Pears.

Except for [`AccessibilityHeadingLevel.h1`](accessibilityheadinglevel/h1.md), be sure to precede all leveled headings by another heading with a level that’s one less.

## Topics

### Getting the heading level

- [`AccessibilityHeadingLevel.h1`](accessibilityheadinglevel/h1.md) — Level 1 heading.
- [`AccessibilityHeadingLevel.h2`](accessibilityheadinglevel/h2.md) — Level 2 heading.
- [`AccessibilityHeadingLevel.h3`](accessibilityheadinglevel/h3.md) — Level 3 heading.
- [`AccessibilityHeadingLevel.h4`](accessibilityheadinglevel/h4.md) — Level 4 heading.
- [`AccessibilityHeadingLevel.h5`](accessibilityheadinglevel/h5.md) — Level 5 heading.
- [`AccessibilityHeadingLevel.h6`](accessibilityheadinglevel/h6.md) — Level 6 heading.
- [`AccessibilityHeadingLevel.unspecified`](accessibilityheadinglevel/unspecified.md) — A heading without a hierarchy.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Describing content

- [`accessibilityTextContentType(_:)`](view/accessibilitytextcontenttype(__)~b0272f.md) — Sets an accessibility text content type.
- [`accessibilityHeading(_:)`](view/accessibilityheading(__)~6ac0e4.md) — Sets the accessibility level of this heading.
- [`AccessibilityTextContentType`](accessibilitytextcontenttype.md) — Textual context that assistive technologies can use to improve the presentation of spoken text.
