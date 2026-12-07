---
title: "IntentValueExpressing"
path: /documentation/appintents/intentvalueexpressing
url: https://developer.apple.com/documentation/appintents/intentvalueexpressing
kind: protocol
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# IntentValueExpressing

*Protocol*

A protocol for types that can create intent value expressions.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
protocol IntentValueExpressing : Sendable
```

## Overview

`IntentValueExpressing` enables types to participate in the lazy evaluation system of the App Intents framework. Types conforming to this protocol can create expressions that are evaluated only when needed, improving performance by deferring potentially expensive conversions.

This protocol forms the foundation of the lazy evaluation mechanism in the intent value conversion system.

## Topics

### Instance Methods

- [`makeExpression()`](intentvalueexpressing/makeexpression().md) — Creates an intent value expression that represents this value.

## Relationships

### Inherits From

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Inherited By

- [`IntentValueConvertible`](intentvalueconvertible.md) — A protocol that allows the system to use types to as app intent parameters or properties.
- [`IntentValueConvertibleWrapper`](intentvalueconvertiblewrapper.md) — A protocol for types that wrap another intent value that supports conversion.

### Conforming Types

- [`IntentCurrencyAmount`](intentcurrencyamount.md) — An amount of money to transfer during a financial transaction.
- [`IntentFile`](intentfile.md) — An interface for providing an app entity that represents an on-disk file or file-based resource.
- [`IntentPaymentMethod`](intentpaymentmethod.md) — Information about a form of payment supported by your app.
- [`IntentPerson`](intentperson.md) — Information that identifies a person participating in an intents-based interaction.
- [`IntentValueContainer`](intentvaluecontainer.md) — A container that stores a value that supports intent value conversion.
- [`StringSearchCriteria`](stringsearchcriteria.md) — A type that tells your app to match its items against a provided string.
- [`SystemShortcut`](systemshortcut.md) — An opaque reference to a user-configured action for use in a widget button.

## See Also

### Type conversions

- [`IntentValueConvertible`](intentvalueconvertible.md) — A protocol that allows the system to use types to as app intent parameters or properties.
- [`IntentValueConvertibleWrapper`](intentvalueconvertiblewrapper.md) — A protocol for types that wrap another intent value that supports conversion.
