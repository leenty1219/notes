---
title: "IntentCancellationReason"
path: /documentation/appintents/intentcancellationreason
url: https://developer.apple.com/documentation/appintents/intentcancellationreason
kind: struct
module: App Intents
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+"
---

# IntentCancellationReason

*Structure*

Reasons for the cancellation of an app intent’s operation.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+

```swift
struct IntentCancellationReason
```

## Overview

This type contains the possible reasons for the cancellation of an app intent. You don’t create instances of this type yourself. Instead, you receive a value in the cancellation handler you pass to the [`withIntentCancellationHandler(operation:onCancel:isolation:)`](cancellableintent/withintentcancellationhandler(operation_oncancel_isolation_)~42fc13.md) method when running your app intent’s code. Use the reason to make decisions about how to respond to the cancellation.

## Topics

### Type Properties

- [`timeout`](intentcancellationreason/timeout.md) — An option that indicates the app intent exceeded the allowed time limit without reporting progress.
- [`userCancelled`](intentcancellationreason/usercancelled.md) — An option that indicates someone explicitly canceled the intent.

## Relationships

### Conforms To

- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Cancelling the intent

- [`withIntentCancellationHandler(operation:onCancel:isolation:)`](cancellableintent/withintentcancellationhandler(operation_oncancel_isolation_)~42fc13.md) — Runs an operation with a cancellation handler that receives a cancellation reason.
