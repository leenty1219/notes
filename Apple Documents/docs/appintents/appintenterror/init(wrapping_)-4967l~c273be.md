---
title: "init(wrapping:)"
path: /documentation/appintents/appintenterror/init(wrapping:)-4967l
url: https://developer.apple.com/documentation/appintents/appintenterror/init(wrapping:)-4967l
kind: init
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(wrapping:)

*Initializer*

Creates an error by wrapping an existing localized error.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
init(wrapping error: some CustomLocalizedStringResourceConvertible & Error)
```

## Parameters

- `error`: The error to wrap.

## Discussion

Conform your custom [`Error`](../../swift/error.md) to [`CustomLocalizedStringResourceConvertible`](../../foundation/customlocalizedstringresourceconvertible.md) to provide a localized description of the error.

The system calls this initializer for errors thrown from [`perform()`](../appintent/perform().md) that conform to [`CustomLocalizedStringResourceConvertible`](../../foundation/customlocalizedstringresourceconvertible.md).

If the error conforms to both [`CustomLocalizedStringResourceConvertible`](../../foundation/customlocalizedstringresourceconvertible.md) and [`CustomAppIntentErrorConvertible`](../customappintenterrorconvertible.md), the system uses only [`CustomAppIntentErrorConvertible`](../customappintenterrorconvertible.md).
