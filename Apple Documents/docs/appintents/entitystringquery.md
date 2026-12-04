---
title: "EntityStringQuery"
path: /documentation/appintents/entitystringquery
url: https://developer.apple.com/documentation/appintents/entitystringquery
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# EntityStringQuery

*Protocol*

An interface that locates entities using arbitrary string input.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol EntityStringQuery : EntityQuery
```

## Mentioned in

- [Defining app entities for your custom data types](defining-app-entities-for-your-custom-data-types.md)

## Overview

EntityStringQuery adds to a [`EntityQuery`](entityquery.md) the ability to query instances by `String`. The `String` value against which entities are matched typically represents the name a user would use to refer to a particular instance.

## Topics

### Searching for entities

- [`entities(matching:)`](entitystringquery/entities(matching_)~29608e.md) — Retrieves instances by string.

## Relationships

### Inherits From

- [`DynamicOptionsProvider`](dynamicoptionsprovider.md) — An interface for providing a dynamic list of options for a parameter of your app intent.
- [`EntityQuery`](entityquery.md) — An interface for locating app entity instances by identifier.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
