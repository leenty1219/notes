---
title: "AnyIntentValue"
path: /documentation/appintents/anyintentvalue
url: https://developer.apple.com/documentation/appintents/anyintentvalue
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# AnyIntentValue

*Protocol*

A type the system uses to access a parameter or property value.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol AnyIntentValue : Sendable
```

## Topics

### Getting the value type

- [`Value`](anyintentvalue/value.md)

### Getting type-specific information

- [`title`](anyintentvalue/title.md)
- [`isOptional`](anyintentvalue/isoptional.md)

## Relationships

### Inherits From

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`EntityProperty`](entityproperty.md) — A property wrapper that exposes the associated property to the system.
- [`IntentParameter`](intentparameter.md) — A property wrapper that indicates the associated property is an input argument of the app intent.
- [`IntentParameterContext`](intentparametercontext.md) — A type that provides information about an associated parameter during value resolution.

## See Also

### Foundational types

- [`AppValue`](appvalue.md) — An interface that describes conceptual types you use in app intents.
