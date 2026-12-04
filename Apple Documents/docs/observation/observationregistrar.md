---
title: "ObservationRegistrar"
path: /documentation/observation/observationregistrar
url: https://developer.apple.com/documentation/observation/observationregistrar
kind: struct
module: Observation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# ObservationRegistrar

*Structure*

Provides storage for tracking and access to data changes.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct ObservationRegistrar
```

## Overview

You don’t need to create an instance of `ObservationRegistrar` when using the [`Observable()`](observable().md) macro to indicate observability of a type.

## Topics

### Creating an observation registrar

- [`init()`](observationregistrar/init().md) — Creates an instance of the observation registrar.

### Receiving change notifications

- [`willSet(_:keyPath:)`](observationregistrar/willset(__keypath_)~dd3fb9.md) — A property observation called before setting the value of the subject.
- [`didSet(_:keyPath:)`](observationregistrar/didset(__keypath_)~d14d20.md) — A property observation called after setting the value of the subject.

### Identifying transactional access

- [`access(_:keyPath:)`](observationregistrar/access(__keypath_)~5eaaa0.md) — Registers access to a specific property for observation.
- [`withMutation(of:keyPath:_:)`](observationregistrar/withmutation(of_keypath___)~589c90.md) — Identifies mutations to the transactions registered for observers.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Change tracking

- [`withObservationTracking(_:onChange:)`](withobservationtracking(__onchange_)~ba55fc.md) — Tracks access to properties.
