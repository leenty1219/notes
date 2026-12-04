---
title: "IntentValueContainer.ConversionContext"
path: /documentation/appintents/intentvaluecontainer/conversioncontext
url: https://developer.apple.com/documentation/appintents/intentvaluecontainer/conversioncontext
kind: struct
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# IntentValueContainer.ConversionContext

*Structure*

A context that provides additional information for value conversion.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct ConversionContext
```

## Overview

The `ConversionContext` encapsulates contextual information that might be needed during the conversion process. Use it to customize how the system converts values to and from containers.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
