---
title: "IntentValueContainer"
path: /documentation/appintents/intentvaluecontainer
url: https://developer.apple.com/documentation/appintents/intentvaluecontainer
kind: struct
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# IntentValueContainer

*Structure*

A container that stores a value that supports intent value conversion.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct IntentValueContainer
```

## Overview

The `IntentValueContainer` structure provides a type-erased wrapper around values that the App Intents framework can use. It encapsulates the actual value as a container element and provides mechanisms for type-safe access and conversion.

This container serves as an intermediate representation when converting between different types.

## Topics

### Structures

- [`IntentValueContainer.ConversionContext`](intentvaluecontainer/conversioncontext.md) — A context that provides additional information for value conversion.

### Operators

- [`==(_:_:)`](intentvaluecontainer/==(____)~01cdb1.md) — Returns a Boolean value indicating whether two containers are equal.

### Default Implementations

- [IntentValueExpressing Implementations](intentvaluecontainer/intentvalueexpressing-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`IntentValueExpressing`](intentvalueexpressing.md) — A protocol for types that can create intent value expressions.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Intent queries

- [`IntentValueQuery`](intentvaluequery.md) — A query that provides entity values to the system; for example, for visual intelligence search.
- [`IntentValueExpression`](intentvalueexpression.md) — A type that represents a lazily evaluated intent value.
