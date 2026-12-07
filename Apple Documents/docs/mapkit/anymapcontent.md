---
title: "AnyMapContent"
path: /documentation/mapkit/anymapcontent
url: https://developer.apple.com/documentation/mapkit/anymapcontent
kind: struct
module: MapKit
platforms: "iOS 17.5+, iPadOS 17.5+, Mac Catalyst 17.5+, macOS 14.5+, tvOS 17.5+, visionOS 1.2+, watchOS 10.5+"
---

# AnyMapContent

*Structure*

A type-erased map content.

**Availability:** iOS 17.5+, iPadOS 17.5+, Mac Catalyst 17.5+, macOS 14.5+, tvOS 17.5+, visionOS 1.2+, watchOS 10.5+

```swift
@MainActor @preconcurrency struct AnyMapContent
```

## Overview

An `AnyMapContent` allows changing the type of content used in a given map view.

## Topics

### Initializers

- [`init(_:)`](anymapcontent/init(__)~00a2b9.md) — Create an instance that type-erases `base`.

## Relationships

### Conforms To

- [`MapContent`](mapcontent.md) — A protocol used to construct map content such as controls, markers, and annotations.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
