---
title: "init(wrapping:)"
path: /documentation/appintents/appintenterror/init(wrapping:)-2lmed
url: https://developer.apple.com/documentation/appintents/appintenterror/init(wrapping:)-2lmed
kind: init
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(wrapping:)

*Initializer*

Creates an error from a custom app intent convertible value.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
init(wrapping convertible: some CustomAppIntentErrorConvertible)
```

## Parameters

- `convertible`: The object to wrap.

## Discussion

The system calls this initializer for errors thrown from [`perform()`](../appintent/perform().md) that conform to [`CustomAppIntentErrorConvertible`](../customappintenterrorconvertible.md).

If the error conforms to both [`CustomLocalizedStringResourceConvertible`](../../foundation/customlocalizedstringresourceconvertible.md) and [`CustomAppIntentErrorConvertible`](../customappintenterrorconvertible.md), the system uses only [`CustomAppIntentErrorConvertible`](../customappintenterrorconvertible.md).
