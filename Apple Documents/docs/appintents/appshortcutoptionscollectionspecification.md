---
title: "AppShortcutOptionsCollectionSpecification"
path: /documentation/appintents/appshortcutoptionscollectionspecification
url: https://developer.apple.com/documentation/appintents/appshortcutoptionscollectionspecification
kind: protocol
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# AppShortcutOptionsCollectionSpecification

*Protocol*

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
protocol AppShortcutOptionsCollectionSpecification<Value> : Sendable, Sequence where Self.Element == any AppShortcutOptionsCollectionProtocol
```

## Topics

### Associated Types

- [`Value`](appshortcutoptionscollectionspecification/value.md)

## Relationships

### Inherits From

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### App Shortcut options

- [`AppShortcutOptionsCollection`](appshortcutoptionscollection.md) — Represents a collection of options for parameters of an App Shortcut.
- [`AppShortcutOptionsCollectionProtocol`](appshortcutoptionscollectionprotocol.md)
- [`AppShortcutOptionsCollectionSpecificationBuilder`](appshortcutoptionscollectionspecificationbuilder.md)
