---
title: "IntentPaymentMethod.PaymentType"
path: /documentation/appintents/intentpaymentmethod/paymenttype-swift.enum
url: https://developer.apple.com/documentation/appintents/intentpaymentmethod/paymenttype-swift.enum
kind: enum
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentPaymentMethod.PaymentType

*Enumeration*

Constants that describe the available payment options, such as credit cards or bank accounts.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
enum PaymentType
```

## Topics

### Getting the payment options

- [`IntentPaymentMethod.PaymentType.applePay`](paymenttype-swift.enum/applepay.md)
- [`IntentPaymentMethod.PaymentType.brokerage`](paymenttype-swift.enum/brokerage.md)
- [`IntentPaymentMethod.PaymentType.checking`](paymenttype-swift.enum/checking.md)
- [`IntentPaymentMethod.PaymentType.credit`](paymenttype-swift.enum/credit.md)
- [`IntentPaymentMethod.PaymentType.debit`](paymenttype-swift.enum/debit.md)
- [`IntentPaymentMethod.PaymentType.prepaid`](paymenttype-swift.enum/prepaid.md)
- [`IntentPaymentMethod.PaymentType.savings`](paymenttype-swift.enum/savings.md)
- [`IntentPaymentMethod.PaymentType.store`](paymenttype-swift.enum/store.md)
- [`IntentPaymentMethod.PaymentType.unknown`](paymenttype-swift.enum/unknown.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the payment details

- [`paymentType`](paymenttype-swift.property.md) — The kind of payment method, such as a credit card or bank account
- [`name`](name.md) — The user-visible name of the payment method
- [`identificationHint`](identificationhint.md) — A hint making it easier for the user to identify the payment method among others of similar name or type, such as the last several digits of a credit card number
- [`icon`](icon.md) — The icon or image representing this payment method
