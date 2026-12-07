---
title: "IntentPaymentMethod"
path: /documentation/appintents/intentpaymentmethod
url: https://developer.apple.com/documentation/appintents/intentpaymentmethod
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentPaymentMethod

*Structure*

Information about a form of payment supported by your app.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct IntentPaymentMethod
```

## Mentioned in

- [Adding parameters to an app intent](adding-parameters-to-an-app-intent.md)
- [Defining app entities for your custom data types](defining-app-entities-for-your-custom-data-types.md)

## Overview

An `IntentPaymentMethod` type describes a way someone pays for goods and services. This type contains information you can display in your interface to convey the payment type to people. Specifically, it stores the name of the payment service and an icon for any related brand information. Typical payment methods include credit cards and bank accounts.

## Topics

### Creating a payment method

- [`init(type:name:identificationHint:icon:)`](intentpaymentmethod/init(type_name_identificationhint_icon_)~05a8b3.md)

### Getting the payment details

- [`paymentType`](intentpaymentmethod/paymenttype-swift.property.md) — The kind of payment method, such as a credit card or bank account
- [`name`](intentpaymentmethod/name.md) — The user-visible name of the payment method
- [`identificationHint`](intentpaymentmethod/identificationhint.md) — A hint making it easier for the user to identify the payment method among others of similar name or type, such as the last several digits of a credit card number
- [`icon`](intentpaymentmethod/icon.md) — The icon or image representing this payment method
- [`IntentPaymentMethod.PaymentType`](intentpaymentmethod/paymenttype-swift.enum.md) — Constants that describe the available payment options, such as credit cards or bank accounts.

### Type Aliases

- [`IntentPaymentMethod.Specification`](intentpaymentmethod/specification.md)
- [`IntentPaymentMethod.UnwrappedType`](intentpaymentmethod/unwrappedtype.md)
- [`IntentPaymentMethod.ValueType`](intentpaymentmethod/valuetype.md)

### Type Properties

- [`defaultResolverSpecification`](intentpaymentmethod/defaultresolverspecification.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomLocalizedStringResourceConvertible`](../foundation/customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.
- [`DisplayRepresentable`](displayrepresentable.md) — An interface for providing a dynamic visual representation of a specific type and instances of that type.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`InstanceDisplayRepresentable`](instancedisplayrepresentable.md) — An interface for providing the visual representation for an instance of a specific type.
- [`IntentValueConvertible`](intentvalueconvertible.md) — A protocol that allows the system to use types to as app intent parameters or properties.
- [`IntentValueExpressing`](intentvalueexpressing.md) — A protocol for types that can create intent value expressions.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`TypeDisplayRepresentable`](typedisplayrepresentable.md) — An interface for providing the visual representation of a specific type.

## See Also

### Monetary types

- [`IntentCurrencyAmount`](intentcurrencyamount.md) — An amount of money to transfer during a financial transaction.
