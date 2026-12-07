---
title: "NSSetUncaughtExceptionHandler(_:)"
path: /documentation/foundation/nssetuncaughtexceptionhandler(_:)
url: https://developer.apple.com/documentation/foundation/nssetuncaughtexceptionhandler(_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSSetUncaughtExceptionHandler(_:)

*Function*

Changes the top-level error handler.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSSetUncaughtExceptionHandler(_: ((NSException) -> Void)?)
```

## Discussion

Sets the top-level error-handling function where you can perform last-minute logging before the program terminates.

## See Also

### Related Documentation

- [`NSGetUncaughtExceptionHandler()`](nsgetuncaughtexceptionhandler().md) — Returns the top-level error handler.
- [`reportException(_:)`](../appkit/nsapplication/reportexception(__)~1c184e.md) — Logs a given exception by calling `NSLog()`.

### Functions

- [`NSGetUncaughtExceptionHandler()`](nsgetuncaughtexceptionhandler().md) — Returns the top-level error handler.
