---
title: "IntentValueConvertible"
path: /documentation/appintents/intentvalueconvertible
url: https://developer.apple.com/documentation/appintents/intentvalueconvertible
kind: protocol
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# IntentValueConvertible

*Protocol*

A protocol that allows the system to use types to as app intent parameters or properties.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
protocol IntentValueConvertible : IntentValueExpressing
```

## Overview

A type that conforms to `IntentValueConvertible` enables the App Intents framework to convert it to and from intent value containers. This protocol forms the foundation of the App Intents type conversion system, enabling seamless data exchange between your app and the AppIntents framework.

To make a custom type usable in AppIntents, conform it to this protocol by implementing the required [`makeContainer(context:)`](intentvalueconvertible/makecontainer(context_)~640c62.md) method.

## Topics

### Instance Methods

- [`makeContainer(context:)`](intentvalueconvertible/makecontainer(context_)~640c62.md) — Creates an intent value container that represents this value.

## Relationships

### Inherits From

- [`IntentValueExpressing`](intentvalueexpressing.md) — A protocol for types that can create intent value expressions.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Inherited By

- [`IntentValueConvertibleWrapper`](intentvalueconvertiblewrapper.md) — A protocol for types that wrap another intent value that supports conversion.

### Conforming Types

- [`IntentCurrencyAmount`](intentcurrencyamount.md) — An amount of money to transfer during a financial transaction.
- [`IntentFile`](intentfile.md) — An interface for providing an app entity that represents an on-disk file or file-based resource.
- [`IntentPaymentMethod`](intentpaymentmethod.md) — Information about a form of payment supported by your app.
- [`IntentPerson`](intentperson.md) — Information that identifies a person participating in an intents-based interaction.
- [`StringSearchCriteria`](stringsearchcriteria.md) — A type that tells your app to match its items against a provided string.
- [`SystemShortcut`](systemshortcut.md) — An opaque reference to a user-configured action for use in a widget button.

## See Also

### Type conversions

- [`IntentValueConvertibleWrapper`](intentvalueconvertiblewrapper.md) — A protocol for types that wrap another intent value that supports conversion.
- [`IntentValueExpressing`](intentvalueexpressing.md) — A protocol for types that can create intent value expressions.
