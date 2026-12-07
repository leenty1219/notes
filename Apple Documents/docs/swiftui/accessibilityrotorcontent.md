---
title: "AccessibilityRotorContent"
path: /documentation/swiftui/accessibilityrotorcontent
url: https://developer.apple.com/documentation/swiftui/accessibilityrotorcontent
kind: protocol
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AccessibilityRotorContent

*Protocol*

Content within an accessibility rotor.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@MainActor @preconcurrency protocol AccessibilityRotorContent
```

## Overview

Generally generated from control flow constructs like `ForEach` and `if`, and `AccessibilityRotorEntry`.

A type conforming to this protocol inherits `@preconcurrency @MainActor` isolation from the protocol if the conformance is included in the type’s base declaration:

```swift
struct MyCustomType: Transition {
    // `@preconcurrency @MainActor` isolation by default
}
```

Isolation to the main actor is the default, but it’s not required. Declare the conformance in an extension to opt out of main actor isolation:

```swift
extension MyCustomType: Transition {
    // `nonisolated` by default
}
```

## Topics

### Supporting types

- [`body`](accessibilityrotorcontent/body-swift.property.md) — The internal content of this `AccessibilityRotorContent`.
- [`Body`](accessibilityrotorcontent/body-swift.associatedtype.md) — The type for the internal content of this `AccessibilityRotorContent`.

## Relationships

### Conforming Types

- [`AccessibilityRotorEntry`](accessibilityrotorentry.md) — A struct representing an entry in an Accessibility Rotor.
- [`ForEach`](foreach.md) — A structure that computes views on demand from an underlying collection of identified data.
- [`Group`](group.md) — A type that collects multiple instances of a content type — like views, scenes, or commands — into a single unit.
- [`TupleContent`](tuplecontent.md) — Content created from a tuple of content to be treated as siblings.

## See Also

### Creating rotors

- [`AccessibilityRotorContentBuilder`](accessibilityrotorcontentbuilder.md) — Result builder you use to generate rotor entry content.
- [`AccessibilityRotorEntry`](accessibilityrotorentry.md) — A struct representing an entry in an Accessibility Rotor.
