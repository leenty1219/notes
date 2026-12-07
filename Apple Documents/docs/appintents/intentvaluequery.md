---
title: "IntentValueQuery"
path: /documentation/appintents/intentvaluequery
url: https://developer.apple.com/documentation/appintents/intentvaluequery
kind: protocol
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# IntentValueQuery

*Protocol*

A query that provides entity values to the system; for example, for visual intelligence search.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
protocol IntentValueQuery : PersistentlyIdentifiable, _SupportsAppDependencies, Sendable
```

## Topics

### Associated Types

- [`Input`](intentvaluequery/input.md)
- [`Result`](intentvaluequery/result.md)
- [`ResultValue`](intentvaluequery/resultvalue.md)

### Initializers

- [`init()`](intentvaluequery/init().md)

### Instance Methods

- [`values(for:)`](intentvaluequery/values(for_)~917a76.md)

### Type Aliases

- [`IntentValueQuery.ExecutionTargets`](intentvaluequery/executiontargets.md)

### Type Properties

- [`allowedExecutionTargets`](intentvaluequery/allowedexecutiontargets.md) — A set of targets that can run this query.

## Relationships

### Inherits From

- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Intent queries

- [`IntentValueContainer`](intentvaluecontainer.md) — A container that stores a value that supports intent value conversion.
- [`IntentValueExpression`](intentvalueexpression.md) — A type that represents a lazily evaluated intent value.
