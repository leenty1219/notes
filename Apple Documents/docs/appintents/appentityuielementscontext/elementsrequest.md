---
title: "AppEntityUIElementsContext.ElementsRequest"
path: /documentation/appintents/appentityuielementscontext/elementsrequest
url: https://developer.apple.com/documentation/appintents/appentityuielementscontext/elementsrequest
kind: enum
module: App Intents
platforms: "iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, tvOS 18.4+, visionOS 2.4+, watchOS 11.4+"
---

# AppEntityUIElementsContext.ElementsRequest

*Enumeration*

A type that describes which UI elements the system is requesting.

**Availability:** iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, tvOS 18.4+, visionOS 2.4+, watchOS 11.4+

```swift
enum ElementsRequest
```

## Topics

### Enumeration Cases

- [`AppEntityUIElementsContext.ElementsRequest.selected`](elementsrequest/selected.md) — Any elements that are currently selected should be provided.
- [`AppEntityUIElementsContext.ElementsRequest.visible(rect:)`](elementsrequest/visible(rect_)~d31f01.md) — Any visible elements that intersect the given rect should be provided.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
