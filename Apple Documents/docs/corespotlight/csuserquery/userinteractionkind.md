---
title: "CSUserQuery.UserInteractionKind"
path: /documentation/corespotlight/csuserquery/userinteractionkind
url: https://developer.apple.com/documentation/corespotlight/csuserquery/userinteractionkind
kind: enum
module: Core Spotlight
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# CSUserQuery.UserInteractionKind

*Enumeration*

Constants that indicate how someone engaged with search-related content.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
enum UserInteractionKind
```

## Topics

### Getting the interaction types

- [`default`](userinteractionkind/default.md)
- [`CSUserQuery.UserInteractionKind.select`](userinteractionkind/select.md)
- [`CSUserQuery.UserInteractionKind.focus`](userinteractionkind/focus.md)

### Creating an interaction kind

- [`init(rawValue:)`](userinteractionkind/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Improving the quality of ranked results

- [`userEngaged(_:visibleItems:interaction:)`](userengaged(__visibleitems_interaction_)~e0a3c4.md) — Notifies the system that someone engaged with a specific search result in your app’s interface.
- [`userEngaged(_:visibleSuggestions:interaction:)`](userengaged(__visiblesuggestions_interaction_)~bb349c.md) — Notifies the system that someone engaged with a specific text completion in your app’s interface.
