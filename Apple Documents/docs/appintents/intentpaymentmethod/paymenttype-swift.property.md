---
title: "paymentType"
path: /documentation/appintents/intentpaymentmethod/paymenttype-swift.property
url: https://developer.apple.com/documentation/appintents/intentpaymentmethod/paymenttype-swift.property
kind: property
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# paymentType

*Instance Property*

The kind of payment method, such as a credit card or bank account

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
var paymentType: IntentPaymentMethod.PaymentType { get }
```

## See Also

### Getting the payment details

- [`name`](name.md) — The user-visible name of the payment method
- [`identificationHint`](identificationhint.md) — A hint making it easier for the user to identify the payment method among others of similar name or type, such as the last several digits of a credit card number
- [`icon`](icon.md) — The icon or image representing this payment method
- [`IntentPaymentMethod.PaymentType`](paymenttype-swift.enum.md) — Constants that describe the available payment options, such as credit cards or bank accounts.
