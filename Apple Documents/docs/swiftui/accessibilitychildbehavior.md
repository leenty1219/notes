---
title: "AccessibilityChildBehavior"
path: /documentation/swiftui/accessibilitychildbehavior
url: https://developer.apple.com/documentation/swiftui/accessibilitychildbehavior
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# AccessibilityChildBehavior

*Structure*

Defines the behavior for the child elements of the new parent element.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct AccessibilityChildBehavior
```

## Topics

### Getting behaviors

- [`combine`](accessibilitychildbehavior/combine.md) — Any child accessibility element’s properties are merged into the new accessibility element.
- [`contain`](accessibilitychildbehavior/contain.md) — Any child accessibility elements become children of the new accessibility element.
- [`ignore`](accessibilitychildbehavior/ignore.md) — Any child accessibility elements become hidden.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Creating accessible elements

- [`accessibilityElement(children:)`](view/accessibilityelement(children_)~6824e6.md) — Creates a new accessibility element, or modifies the [`AccessibilityChildBehavior`](accessibilitychildbehavior.md) of the existing accessibility element.
- [`accessibilityChildren(children:)`](view/accessibilitychildren(children_)~78c0c0.md) — Replaces the existing accessibility element’s children with one or more new synthetic accessibility elements.
- [`accessibilityRepresentation(representation:)`](view/accessibilityrepresentation(representation_)~6560e2.md) — Replaces one or more accessibility elements for this view with new accessibility elements.
