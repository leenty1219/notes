---
title: "identificationHint"
path: /documentation/appintents/intentpaymentmethod/identificationhint
url: https://developer.apple.com/documentation/appintents/intentpaymentmethod/identificationhint
kind: property
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# identificationHint

*Instance Property*

A hint making it easier for the user to identify the payment method among others of similar name or type, such as the last several digits of a credit card number

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
var identificationHint: String? { get }
```

## See Also

### Getting the payment details

- [`paymentType`](paymenttype-swift.property.md) — The kind of payment method, such as a credit card or bank account
- [`name`](name.md) — The user-visible name of the payment method
- [`icon`](icon.md) — The icon or image representing this payment method
- [`IntentPaymentMethod.PaymentType`](paymenttype-swift.enum.md) — Constants that describe the available payment options, such as credit cards or bank accounts.
