---
title: "AccessibilitySystemRotor"
path: /documentation/swiftui/accessibilitysystemrotor
url: https://developer.apple.com/documentation/swiftui/accessibilitysystemrotor
kind: struct
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AccessibilitySystemRotor

*Structure*

Designates a Rotor that replaces one of the automatic, system-provided Rotors with a developer-provided Rotor.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct AccessibilitySystemRotor
```

## Topics

### Iterating through text

- [`textFields`](accessibilitysystemrotor/textfields.md) — System Rotor allowing users to iterate through all text fields.
- [`boldText`](accessibilitysystemrotor/boldtext.md) — System Rotor allowing users to iterate through all the ranges of bolded text.
- [`italicText`](accessibilitysystemrotor/italictext.md) — System Rotor allowing users to iterate through all the ranges of italicized text.
- [`underlineText`](accessibilitysystemrotor/underlinetext.md) — System Rotor allowing users to iterate through all the ranges of underlined text.
- [`misspelledWords`](accessibilitysystemrotor/misspelledwords.md) — System Rotor allowing users to iterate through all the ranges of mis-spelled words.

### Iterating through headings

- [`headings`](accessibilitysystemrotor/headings.md) — System Rotor allowing users to iterate through all headings.
- [`headings(level:)`](accessibilitysystemrotor/headings(level_)~3d5f6b.md) — System Rotors allowing users to iterate through all headings, of various heading levels.

### Iterating through links

- [`links`](accessibilitysystemrotor/links.md) — System Rotor allowing users to iterate through all links.
- [`links(visited:)`](accessibilitysystemrotor/links(visited_)~d96d92.md) — System Rotors allowing users to iterate through links or visited links.

### Iterating through other elements

- [`images`](accessibilitysystemrotor/images.md) — System Rotor allowing users to iterate through all images.
- [`landmarks`](accessibilitysystemrotor/landmarks.md) — System Rotor allowing users to iterate through all landmarks.
- [`lists`](accessibilitysystemrotor/lists.md) — System Rotor allowing users to iterate through all lists.
- [`tables`](accessibilitysystemrotor/tables.md) — System Rotor allowing users to iterate through all tables.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
