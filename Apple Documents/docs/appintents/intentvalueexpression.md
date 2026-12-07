---
title: "IntentValueExpression"
path: /documentation/appintents/intentvalueexpression
url: https://developer.apple.com/documentation/appintents/intentvalueexpression
kind: struct
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# IntentValueExpression

*Structure*

A type that represents a lazily evaluated intent value.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct IntentValueExpression
```

## Overview

`IntentValueExpression` provides a mechanism for lazy evaluation of intent values, allowing values to be converted to containers only when needed. This approach improves performance by deferring potentially expensive conversions until they’re actually required.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Intent queries

- [`IntentValueQuery`](intentvaluequery.md) — A query that provides entity values to the system; for example, for visual intelligence search.
- [`IntentValueContainer`](intentvaluecontainer.md) — A container that stores a value that supports intent value conversion.
