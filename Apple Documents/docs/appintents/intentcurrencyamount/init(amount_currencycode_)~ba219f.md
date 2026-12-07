---
title: "init(amount:currencyCode:)"
path: /documentation/appintents/intentcurrencyamount/init(amount:currencycode:)
url: https://developer.apple.com/documentation/appintents/intentcurrencyamount/init(amount:currencycode:)
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(amount:currencyCode:)

*Initializer*

Creates a IntentCurrencyAmount from a monetary amount and a currency code.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init(amount: Decimal, currencyCode: String)
```

## Parameters

- `amount`: Monetary amount
- `currencyCode`: ISO 4217 currency code that applies to the monetary amount.
