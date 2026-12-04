---
title: "IntentCurrencyAmount"
path: /documentation/appintents/intentcurrencyamount
url: https://developer.apple.com/documentation/appintents/intentcurrencyamount
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentCurrencyAmount

*Structure*

An amount of money to transfer during a financial transaction.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct IntentCurrencyAmount
```

## Mentioned in

- [Adding parameters to an app intent](adding-parameters-to-an-app-intent.md)
- [Defining app entities for your custom data types](defining-app-entities-for-your-custom-data-types.md)

## Topics

### Creating a currency type

- [`init(amount:currencyCode:)`](intentcurrencyamount/init(amount_currencycode_)~ba219f.md) — Creates a IntentCurrencyAmount from a monetary amount and a currency code.

### Getting the currency details

- [`amount`](intentcurrencyamount/amount.md) — The monetary amount.
- [`currencyCode`](intentcurrencyamount/currencycode.md) — The ISO 4217 currency code that applies to the monetary amount.

### Type Aliases

- [`IntentCurrencyAmount.Specification`](intentcurrencyamount/specification.md)
- [`IntentCurrencyAmount.UnwrappedType`](intentcurrencyamount/unwrappedtype.md)
- [`IntentCurrencyAmount.ValueType`](intentcurrencyamount/valuetype.md)

### Type Properties

- [`defaultResolverSpecification`](intentcurrencyamount/defaultresolverspecification.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomLocalizedStringResourceConvertible`](../foundation/customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.
- [`DisplayRepresentable`](displayrepresentable.md) — An interface for providing a dynamic visual representation of a specific type and instances of that type.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`InstanceDisplayRepresentable`](instancedisplayrepresentable.md) — An interface for providing the visual representation for an instance of a specific type.
- [`IntentValueConvertible`](intentvalueconvertible.md) — A protocol that allows the system to use types to as app intent parameters or properties.
- [`IntentValueExpressing`](intentvalueexpressing.md) — A protocol for types that can create intent value expressions.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`TypeDisplayRepresentable`](typedisplayrepresentable.md) — An interface for providing the visual representation of a specific type.

## See Also

### Monetary types

- [`IntentPaymentMethod`](intentpaymentmethod.md) — Information about a form of payment supported by your app.
